//! 否定標準形の節を番号で持つ配列（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! Lean の `NNF` に一対一に対応する `NnfNode` を、子を番号で指す平らな配列に置く。
//! 節は枝の作業の間だけ生き、枝を出るときに `truncate` で長さを戻す。判定の
//! 手続きの中で作る NNF の節（配列の節）の生成は `Operation::Node` で数え、
//! 個別の後始末の予約を持たない（設計書 01-12「Refinement coefficients and primitive-operation accounting」。
//! `AccountingWork` の操作数は例示で、どの生成に `create` を使うかは
//! 定めない）。破棄は `truncate` が戻す節ごとに `Operation::Element` を数える。
//!
//! 節を足す操作は `Operation::Node`、長さを戻す操作は戻す節ごとに
//! `Operation::Element` を、その操作の直前に数える（設計書 01-12「Refinement coefficients
//! and primitive-operation accounting」）。
//!
//! 線形化は `Term` の 4 形（整数・加算・負号・整数倍）を線形式へ写し、残る 16 形を
//! 鍵の表の最初の構造一致で引く（Lean の `linearize`・`keyCoefficients`、設計書 01-12
//! 「Core calculus formalization with refinements」）。項の子は明示の積み重ねで辿り、項を一つ訪ねるごとに
//! `Operation::Node`、係数を一つ作るごとに `Operation::Element` を、その仕事の直前に数える。
//!
//! 正規化は `Pred` の 14 構成子を極性とともに写す（Lean の `normalize`・`normalizeBound`、
//! 設計書 01-12「Closed predicate evaluation and capture」）。`And`・`Or`・`Not` の入れ子は明示の積み重ねで
//! 下りて組み立て、線形化できない比較は `Ok(None)` を返す（真へ置き換えない）。原子は
//! `proof::term` の数える複製で写し、符号を保つ。
//!
//! 述語への写しは、線形式を `le` の左辺に置く右へ入れ子にした `add` の鎖へ写し
//! （Lean の `linearTerm`・`Linear.toPred`）、否定標準形の節の番号を明示の積み重ねで
//! 辿って述語へ写す（Lean の `NNF.toPred`）。`add` の鎖は鍵の数に比例して深くなるので、
//! 後ろから畳んで組み立て、Rust のスタックを積まない（設計書 02-01「Function calls and the
//! language implementation stack」）。

use super::certificate::Linear;
use super::coefficient::{Binary, CoefficientFailure, binary, neg};
use super::keys::KeyTable;
use super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::term::{clone_pred, clone_term};
use crate::types::refine::{Pred, Term};

/// 否定標準形の節の番号。配列の添字であり、別の配列の番号とは区別する。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct NnfIx(pub u32);

/// 否定標準形の節。Lean の `NNF` と同じ 6 構成子を持つ。
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NnfNode {
    /// 常に成り立つ。
    Truth,
    /// 常に成り立たない。
    Falsity,
    /// 線形式。
    Linear(Linear),
    /// 署名付きの原子。`negative` が真なら原子の否定を表す。
    Literal {
        /// 原子の述語。
        atom: Pred,
        /// 原子の否定か。
        negative: bool,
    },
    /// 二つの節の連言。
    And(NnfIx, NnfIx),
    /// 二つの節の選言。
    Or(NnfIx, NnfIx),
}

/// 否定標準形の節の配列。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct NnfArena {
    nodes: Vec<NnfNode>,
}

impl NnfArena {
    /// 空の配列。
    pub fn new() -> Self {
        Self::default()
    }

    /// 節を末尾へ足し、その番号を返す。
    ///
    /// 番号は `u32` で持つので、配列が `u32` の数を超えるときは、足さずに
    /// `ProofStop::Malformed` で止める。生成は一節点の `Operation::Node` で数え、
    /// 個別の後始末の予約を持たない（設計書 01-12「Refinement coefficients and primitive-operation accounting」。
    /// `AccountingWork` の操作数は例示で、どの生成に `create` を使うかは定めない）。
    pub fn push<S: ActionSink>(
        &mut self,
        node: NnfNode,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<NnfIx, ProofStop> {
        let Ok(index) = u32::try_from(self.nodes.len()) else {
            return Err(ProofStop::Malformed);
        };
        // 一節点を足す操作を、足す直前に数える。
        meter.work(phase, Operation::Node)?;
        self.nodes.push(node);
        Ok(NnfIx(index))
    }

    /// 節の番号から節を引く。O(1) の読み出しなので計上しない。
    pub fn get(&self, ix: NnfIx) -> Option<&NnfNode> {
        let index = usize::try_from(ix.0).ok()?;
        self.nodes.get(index)
    }

    /// 節の数。
    pub fn len(&self) -> u32 {
        // `push` が `u32` を超える長さを断るので、この変換は失敗しない。
        u32::try_from(self.nodes.len()).unwrap_or(u32::MAX)
    }

    /// 節が空か。`len` の対で、O(1) の読み出しなので計上しない。
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// 長さを `len` に戻す。既に `len` 以下なら何もしない。
    ///
    /// 戻す節の数だけ `Operation::Element` を数える。上限が尽きたときは数えた
    /// 接頭辞の状態を残して止まり、配列は変えない（Lean の `execute` の停止した
    /// 接頭辞と同じ扱いである）。
    pub fn truncate<S: ActionSink>(
        &mut self,
        len: u32,
        phase: Phase,
        meter: &mut StepMeter<'_, S>,
    ) -> Result<(), ProofStop> {
        let Ok(target) = usize::try_from(len) else {
            return Err(ProofStop::Malformed);
        };
        let removed = self.nodes.len().saturating_sub(target);
        if removed == 0 {
            return Ok(());
        }
        let Ok(removed) = u64::try_from(removed) else {
            return Err(ProofStop::Malformed);
        };
        meter.work_many(phase, Operation::Element, removed)?;
        self.nodes.truncate(target);
        Ok(())
    }
}

/// 線形化の途中の待ち。項の子を積み重ねて辿り、Rust のスタックを使わない。
enum LinearTask<'a> {
    /// 一つの項を訪ねる。
    Visit(&'a Term),
    /// 加算の二つの線形式を合成する。
    Add,
    /// 負号の線形式を写す。
    Neg,
    /// 整数倍の線形式を写す。
    Scale(i128),
}

/// `Term` を、鍵の表の順の係数列と定数項の組へ写す（Lean の `linearize`）。
///
/// 整数は零の係数列と定数項に、加算・負号・整数倍は子の線形式の同じ位置の係数と
/// 定数項の演算に写す。残る 16 形は鍵の表の最初の構造一致を引き、その位置の単位係数と
/// 定数項 0 に写す。鍵が無ければ `Ok(None)` を返す。加算の左右の係数列の長さが
/// 違うときも `Ok(None)` とする（Lean の `checkAffine`）。係数が保存幅 `i128` の外に
/// なる演算は `Err(ProofStop::CoefficientRepresentation)` で止め、steps の超過と混ぜない。
///
/// 項の子は `LinearTask` の積み重ねで辿る。項を一つ訪ねるごとに `Operation::Node` を、
/// 係数を一つ作るごとに `Operation::Element` を、その仕事の直前に数える。係数の加算・
/// 整数倍・負号は `proof::coefficient` の一演算として数える。
pub fn linearize<S: ActionSink>(
    keys: &KeyTable,
    term: &Term,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<(Vec<i128>, i128)>, ProofStop> {
    let width = keys.len();
    let mut pending = vec![LinearTask::Visit(term)];
    let mut values: Vec<(Vec<i128>, i128)> = Vec::new();
    while let Some(task) = pending.pop() {
        match task {
            LinearTask::Visit(term) => {
                meter.work(phase, Operation::Node)?;
                match term {
                    Term::Integer(value) => {
                        let coefficients = zero_coefficients(width, phase, meter)?;
                        values.push((coefficients, *value));
                    }
                    Term::Add(left, right) => {
                        // 左から右の順に訪ねる。右を先に積み、左を後から取り出す。
                        pending.push(LinearTask::Add);
                        pending.push(LinearTask::Visit(right));
                        pending.push(LinearTask::Visit(left));
                    }
                    Term::Neg(argument) => {
                        pending.push(LinearTask::Neg);
                        pending.push(LinearTask::Visit(argument));
                    }
                    Term::Scale(factor, argument) => {
                        pending.push(LinearTask::Scale(*factor));
                        pending.push(LinearTask::Visit(argument));
                    }
                    // 残る 16 形は鍵の表だけを読む。鍵に無ければ線形化しない
                    // （Lean の `keyIndex` が none を返す腕と同じである）。
                    Term::Var(..)
                    | Term::Character(..)
                    | Term::Float64(..)
                    | Term::Float32(..)
                    | Term::Decimal { .. }
                    | Term::Boolean(..)
                    | Term::Unit
                    | Term::String(..)
                    | Term::ListValue(..)
                    | Term::BytesValue(..)
                    | Term::MapValue { .. }
                    | Term::SetValue(..)
                    | Term::DataValue { .. }
                    | Term::TargetValue(..)
                    | Term::Field(..)
                    | Term::Measure(..)
                    | Term::App { .. } => match keys.lookup(term, phase, meter)? {
                        Some(index) => {
                            let coefficients = key_coefficients(width, index, phase, meter)?;
                            values.push((coefficients, 0));
                        }
                        None => return Ok(None),
                    },
                }
            }
            LinearTask::Add => {
                let (right, right_bound) = values.pop().ok_or(ProofStop::Malformed)?;
                let (left, left_bound) = values.pop().ok_or(ProofStop::Malformed)?;
                if left.len() != right.len() {
                    return Ok(None);
                }
                let mut coefficients = Vec::new();
                for (left, right) in left.into_iter().zip(right) {
                    let sum = represented(binary(Binary::Add, left, right, phase, meter)?)?;
                    meter.work(phase, Operation::Element)?;
                    coefficients.push(sum);
                }
                let bound =
                    represented(binary(Binary::Add, left_bound, right_bound, phase, meter)?)?;
                values.push((coefficients, bound));
            }
            LinearTask::Neg => {
                let (old, old_bound) = values.pop().ok_or(ProofStop::Malformed)?;
                let mut coefficients = Vec::new();
                for value in old {
                    // Lean の `as.map ((-1) * ·)` と同じく、係数は -1 の乗算で写す。
                    let negated = represented(binary(Binary::Mul, -1, value, phase, meter)?)?;
                    meter.work(phase, Operation::Element)?;
                    coefficients.push(negated);
                }
                let bound = represented(neg(old_bound, phase, meter)?)?;
                values.push((coefficients, bound));
            }
            LinearTask::Scale(factor) => {
                let (old, old_bound) = values.pop().ok_or(ProofStop::Malformed)?;
                let mut coefficients = Vec::new();
                for value in old {
                    let scaled = represented(binary(Binary::Mul, factor, value, phase, meter)?)?;
                    meter.work(phase, Operation::Element)?;
                    coefficients.push(scaled);
                }
                let bound = represented(binary(Binary::Mul, factor, old_bound, phase, meter)?)?;
                values.push((coefficients, bound));
            }
        }
    }
    let Some(result) = values.pop() else {
        return Err(ProofStop::Malformed);
    };
    // 待ちが正しく積まれていれば、根の結果だけが残る。余りは内部の不具合である。
    if !values.is_empty() {
        return Err(ProofStop::Malformed);
    }
    let Ok(width) = usize::try_from(width) else {
        return Err(ProofStop::Malformed);
    };
    if result.0.len() != width {
        return Ok(None);
    }
    Ok(Some(result))
}

/// 長さ `width` の零の係数列を作る（Lean の `List.replicate keys.length 0`）。
fn zero_coefficients<S: ActionSink>(
    width: u32,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<i128>, ProofStop> {
    let mut coefficients = Vec::new();
    for _ in 0..width {
        meter.work(phase, Operation::Element)?;
        coefficients.push(0);
    }
    Ok(coefficients)
}

/// 鍵番号 `key` の単位係数（Lean の `keyCoefficients`）。
///
/// 長さ `n` の係数列を返し、`key < n` なら位置 `key` を 1、他を 0 にする。
/// 範囲外の鍵番号を成功とみなさないのは `KeyTable::lookup`（Lean の `keyIndex`）の
/// 役割であり、この関数は Lean と同じく零の列を返す。係数を一つ作るごとに
/// `Operation::Element` をその直前に数える。
pub fn key_coefficients<S: ActionSink>(
    n: u32,
    key: u32,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<i128>, ProofStop> {
    let mut coefficients = Vec::new();
    for index in 0..n {
        meter.work(phase, Operation::Element)?;
        coefficients.push(if index == key { 1 } else { 0 });
    }
    Ok(coefficients)
}

/// 固定幅の係数の演算の失敗を、証明の停止の理由へ写す。
///
/// 保存幅の外は `ProofStop::CoefficientRepresentation` とし、steps の超過
/// (`ProofStop::StepsExhausted`) と混ぜない。零除数は加算・乗算・負号では起こらないので、
/// 起きたなら内部の不具合として `Malformed` を返す。
fn represented(result: Result<i128, CoefficientFailure>) -> Result<i128, ProofStop> {
    match result {
        Ok(value) => Ok(value),
        Err(CoefficientFailure::NotRepresented) => Err(ProofStop::CoefficientRepresentation),
        Err(CoefficientFailure::ZeroDivisor) => Err(ProofStop::Malformed),
    }
}

/// 正規化の途中の待ち。`And`・`Or` の子を先に正規化し、その二つの結果を組む。
///
/// `Not` は待ちを積まずに子を反対の極性で訪ねるだけなので、長い `Not` の入れ子でも
/// Rust のスタックを積まない（設計書 02-01「Function calls and the language implementation stack」）。
enum NormalizeTask<'a> {
    /// 一つの述語を、指定の極性で正規化する。
    Visit {
        /// 正規化する述語。
        pred: &'a Pred,
        /// 原子の否定を表すか。
        negative: bool,
    },
    /// 二つの子の結果を連言にする。
    And,
    /// 二つの子の結果を選言にする。
    Or,
}

/// 述語を否定標準形へ正規化し、その節の番号を返す（Lean の `normalize`）。
///
/// `negative` が真なら、述語の否定を正規化する。`And`・`Or` は同じ極性で子へ下り、
/// 負のときは De Morgan で連言と選言を入れ替える。`Not` は極性を反転して子へ下りる。
/// 比較 `Eq`・`Le`・`Lt` は `normalizeBound` で線形式へ写し、線形化できないときは
/// `Ok(None)` を返す。原子は符号を保ったまま `Literal` にする（負の `Compare` を
/// 別の比較へ書き換えない。Lean の `normalize` の `_` の腕と同じである）。
///
/// 述語を一つ訪ねるごとに `Operation::Node` を、配列の節を一つ作るごとに
/// `Operation::Node` を、項の節を一つ作るごとに `Operation::Element` を、その仕事の
/// 直前に数える。`Ok(None)` のとき、それまでに作った節は配列に残る。呼ぶ側が枝の
/// 入口の長さへ `truncate` で戻す（このファイルの冒頭の約束）。
pub fn normalize<S: ActionSink>(
    keys: &KeyTable,
    pred: &Pred,
    negative: bool,
    arena: &mut NnfArena,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<NnfIx>, ProofStop> {
    let mut pending = vec![NormalizeTask::Visit { pred, negative }];
    let mut values: Vec<NnfIx> = Vec::new();
    while let Some(task) = pending.pop() {
        match task {
            NormalizeTask::Visit { pred, negative } => {
                // 述語の節を一つ訪ねる。
                meter.work(phase, Operation::Node)?;
                match pred {
                    Pred::True => {
                        let node = if negative {
                            NnfNode::Falsity
                        } else {
                            NnfNode::Truth
                        };
                        values.push(arena.push(node, phase, meter)?);
                    }
                    Pred::False => {
                        let node = if negative {
                            NnfNode::Truth
                        } else {
                            NnfNode::Falsity
                        };
                        values.push(arena.push(node, phase, meter)?);
                    }
                    Pred::Eq(left, right) => {
                        // Lean の `if negative then -1 else 0`。
                        let bound = if negative { -1 } else { 0 };
                        let Some(first) =
                            normalize_bound(keys, left, right, bound, arena, phase, meter)?
                        else {
                            return Ok(None);
                        };
                        let Some(second) =
                            normalize_bound(keys, right, left, bound, arena, phase, meter)?
                        else {
                            return Ok(None);
                        };
                        // 負の等号は二つの不等式の選言、正の等号は連言である。
                        let node = if negative {
                            NnfNode::Or(first, second)
                        } else {
                            NnfNode::And(first, second)
                        };
                        values.push(arena.push(node, phase, meter)?);
                    }
                    Pred::Le(left, right) => {
                        // Lean の `if negative then normalizeBound b a (-1) else normalizeBound a b 0`。
                        let normalized = if negative {
                            normalize_bound(keys, right, left, -1, arena, phase, meter)?
                        } else {
                            normalize_bound(keys, left, right, 0, arena, phase, meter)?
                        };
                        let Some(ix) = normalized else {
                            return Ok(None);
                        };
                        values.push(ix);
                    }
                    Pred::Lt(left, right) => {
                        // Lean の `if negative then normalizeBound b a 0 else normalizeBound a b (-1)`。
                        let normalized = if negative {
                            normalize_bound(keys, right, left, 0, arena, phase, meter)?
                        } else {
                            normalize_bound(keys, left, right, -1, arena, phase, meter)?
                        };
                        let Some(ix) = normalized else {
                            return Ok(None);
                        };
                        values.push(ix);
                    }
                    Pred::And(left, right) => {
                        // 正は連言のまま、負は De Morgan で選言にする。
                        pending.push(if negative {
                            NormalizeTask::Or
                        } else {
                            NormalizeTask::And
                        });
                        pending.push(NormalizeTask::Visit {
                            pred: right,
                            negative,
                        });
                        pending.push(NormalizeTask::Visit {
                            pred: left,
                            negative,
                        });
                    }
                    Pred::Or(left, right) => {
                        // 正は選言のまま、負は De Morgan で連言にする。
                        pending.push(if negative {
                            NormalizeTask::And
                        } else {
                            NormalizeTask::Or
                        });
                        pending.push(NormalizeTask::Visit {
                            pred: right,
                            negative,
                        });
                        pending.push(NormalizeTask::Visit {
                            pred: left,
                            negative,
                        });
                    }
                    Pred::Not(inner) => {
                        // 極性だけを反転して子へ下りる。`Not` の節は作らない。
                        pending.push(NormalizeTask::Visit {
                            pred: inner,
                            negative: !negative,
                        });
                    }
                    // 六つの原子は、符号と内容を保ったまま `Literal` にする。
                    Pred::Compare { .. }
                    | Pred::FloatClass { .. }
                    | Pred::DecimalRepresented(..)
                    | Pred::CharactersIn { .. }
                    | Pred::Member { .. }
                    | Pred::ConstructorIs { .. }
                    | Pred::ObsEq(..) => {
                        let atom = clone_pred(pred, phase, meter)?;
                        values.push(arena.push(
                            NnfNode::Literal { atom, negative },
                            phase,
                            meter,
                        )?);
                    }
                }
            }
            NormalizeTask::And => {
                let right = values.pop().ok_or(ProofStop::Malformed)?;
                let left = values.pop().ok_or(ProofStop::Malformed)?;
                values.push(arena.push(NnfNode::And(left, right), phase, meter)?);
            }
            NormalizeTask::Or => {
                let right = values.pop().ok_or(ProofStop::Malformed)?;
                let left = values.pop().ok_or(ProofStop::Malformed)?;
                values.push(arena.push(NnfNode::Or(left, right), phase, meter)?);
            }
        }
    }
    let Some(result) = values.pop() else {
        return Err(ProofStop::Malformed);
    };
    // 待ちが正しく積まれていれば、根の結果だけが残る。余りは内部の不具合である。
    if !values.is_empty() {
        return Err(ProofStop::Malformed);
    }
    Ok(Some(result))
}

/// `a - b ≤ bound` を一つの線形式へ写す（Lean の `normalizeBound`）。
///
/// Lean と同じく `linearize keys (.add a (.neg b))` を引き、得た定数項 `c` を
/// 右辺へ移して `bound - c` を上端にする。線形化できなければ `Ok(None)` を返す。
/// 保存幅の外の上端は `ProofStop::CoefficientRepresentation` で止め、steps の超過と
/// 混ぜない。`a`・`b` の複製は `proof::term` の数える関数で行い、作る `Neg` と
/// `Add` の節にも `Operation::Element` を数える。
fn normalize_bound<S: ActionSink>(
    keys: &KeyTable,
    a: &Term,
    b: &Term,
    bound: i128,
    arena: &mut NnfArena,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Option<NnfIx>, ProofStop> {
    let left = clone_term(a, phase, meter)?;
    let right = clone_term(b, phase, meter)?;
    // `.neg b` の節を作る。
    meter.work(phase, Operation::Element)?;
    let negated = Term::Neg(Box::new(right));
    // `.add a (.neg b)` の節を作る。
    meter.work(phase, Operation::Element)?;
    let difference = Term::Add(Box::new(left), Box::new(negated));
    let Some((coefficients, constant)) = linearize(keys, &difference, phase, meter)? else {
        return Ok(None);
    };
    // Lean の `bound - c`。固定幅の外は表現の失敗として止める。
    let shifted = represented(binary(Binary::Sub, bound, constant, phase, meter)?)?;
    let linear = Linear {
        coefficients,
        bound: shifted,
    };
    Ok(Some(arena.push(NnfNode::Linear(linear), phase, meter)?))
}

/// 線形式を述語へ写す（Lean の `linearTerm`・`Linear.toPred`）。
///
/// `le (linearTerm keys coefficients) (integer bound)` を作る。`linearTerm` は
/// `add (scale c k) (...)` を右へ入れ子にした形で、深さが鍵の数に比例する。Rust の
/// スタックを積まないよう、対を後ろから前へ畳んで組み立てる。前から積むと、途中の
/// 結果を組み直すたびに深さの分の仕事が要る（設計書 02-01「Function calls and the language implementation
/// stack」）。
///
/// Lean の `linearTerm` は、どちらかの列が尽きた時点で `integer 0` を返す。この関数も
/// 同じく短い方の長さで打ち切り、余った係数も鍵も使わない（`LinearizationExamples.lean`
/// の `(Linear.mk [1,9] 2).toPred [.var 0]` と同じである）。係数 0 の対も省かない
/// （Lean の `linearTerm` は 0 の係数にも `scale 0 k` を作る）。
///
/// 鍵を一つ複製するごとに `proof::term::clone_term` の計上、項の節を一つ作るごとに
/// `Operation::Element` を、その仕事の直前に数える。
pub fn linear_to_pred<S: ActionSink>(
    keys: &KeyTable,
    linear: &Linear,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    // Lean の `(_, _) => .integer 0`。右の入れ子の最も深い節になる。
    meter.work(phase, Operation::Element)?;
    let mut term = Term::Integer(0);
    // 短い方の長さで打ち切る（Lean の `linearTerm` の二つ目の腕）。
    let width = usize::try_from(keys.len()).map_err(|_| ProofStop::Malformed)?;
    let width = width.min(linear.coefficients.len());
    for index in (0..width).rev() {
        // 対を一つ読む仕事。
        meter.work(phase, Operation::Element)?;
        let Some(coefficient) = linear.coefficients.get(index) else {
            return Err(ProofStop::Malformed);
        };
        let index = u32::try_from(index).map_err(|_| ProofStop::Malformed)?;
        let Some(key) = keys.get(index) else {
            return Err(ProofStop::Malformed);
        };
        let key = clone_term(key, phase, meter)?;
        // `.scale c k` の節。
        meter.work(phase, Operation::Element)?;
        let scaled = Term::Scale(*coefficient, Box::new(key));
        // `.add (.scale c k) (...)` の節。
        meter.work(phase, Operation::Element)?;
        term = Term::Add(Box::new(scaled), Box::new(term));
    }
    // 上端の `integer bound`。
    meter.work(phase, Operation::Element)?;
    let bound = Term::Integer(linear.bound);
    // `le` の節。
    meter.work(phase, Operation::Element)?;
    Ok(Pred::Le(term, bound))
}

/// 述語への写しの途中の待ち。`And`・`Or` の子を先に写し、その二つの結果を組む。
enum ToPredTask {
    /// 一つの節を述語へ写す。
    Visit(NnfIx),
    /// 二つの子の結果を連言にする。
    And,
    /// 二つの子の結果を選言にする。
    Or,
}

/// 否定標準形の節を述語へ写す（Lean の `NNF.toPred`）。
///
/// `Truth`・`Falsity` はそれぞれの述語に、`Linear` は `linear_to_pred` に、`Literal` は
/// 原子（`negative` ならその否定）に、`And`・`Or` は二つの子の写しの連言・選言にする。
/// 配列は子を番号で持つ平らな形なので、節の番号を明示の積み重ねで辿り、Rust の
/// スタックを積まない。
///
/// 節を一つ訪ねるごとに `Operation::Node` を、述語の節を一つ作るごとに
/// `Operation::Element` を、その仕事の直前に数える（`linear_to_pred` と `clone_pred` の
/// 計上を含む）。範囲外の番号は言語の規則の失敗ではないので `ProofStop::Malformed` で
/// 止める。
pub fn nnf_to_pred<S: ActionSink>(
    keys: &KeyTable,
    arena: &NnfArena,
    ix: NnfIx,
    phase: Phase,
    meter: &mut StepMeter<'_, S>,
) -> Result<Pred, ProofStop> {
    let mut pending = vec![ToPredTask::Visit(ix)];
    let mut values: Vec<Pred> = Vec::new();
    while let Some(task) = pending.pop() {
        match task {
            ToPredTask::Visit(ix) => {
                meter.work(phase, Operation::Node)?;
                let Some(node) = arena.get(ix) else {
                    return Err(ProofStop::Malformed);
                };
                match node {
                    NnfNode::Truth => {
                        meter.work(phase, Operation::Element)?;
                        values.push(Pred::True);
                    }
                    NnfNode::Falsity => {
                        meter.work(phase, Operation::Element)?;
                        values.push(Pred::False);
                    }
                    NnfNode::Linear(linear) => {
                        values.push(linear_to_pred(keys, linear, phase, meter)?);
                    }
                    NnfNode::Literal { atom, negative } => {
                        // 原子は数える複製で写し、内容を落とさない。
                        let atom = clone_pred(atom, phase, meter)?;
                        if *negative {
                            meter.work(phase, Operation::Element)?;
                            values.push(Pred::Not(Box::new(atom)));
                        } else {
                            values.push(atom);
                        }
                    }
                    NnfNode::And(left, right) => {
                        // 左から右の順に訪ねる。右を先に積み、左を後から取り出す。
                        pending.push(ToPredTask::And);
                        pending.push(ToPredTask::Visit(*right));
                        pending.push(ToPredTask::Visit(*left));
                    }
                    NnfNode::Or(left, right) => {
                        pending.push(ToPredTask::Or);
                        pending.push(ToPredTask::Visit(*right));
                        pending.push(ToPredTask::Visit(*left));
                    }
                }
            }
            ToPredTask::And => {
                let right = values.pop().ok_or(ProofStop::Malformed)?;
                let left = values.pop().ok_or(ProofStop::Malformed)?;
                meter.work(phase, Operation::Element)?;
                values.push(Pred::And(Box::new(left), Box::new(right)));
            }
            ToPredTask::Or => {
                let right = values.pop().ok_or(ProofStop::Malformed)?;
                let left = values.pop().ok_or(ProofStop::Malformed)?;
                meter.work(phase, Operation::Element)?;
                values.push(Pred::Or(Box::new(left), Box::new(right)));
            }
        }
    }
    let Some(result) = values.pop() else {
        return Err(ProofStop::Malformed);
    };
    // 待ちが正しく積まれていれば、根の結果だけが残る。余りは内部の不具合である。
    if !values.is_empty() {
        return Err(ProofStop::Malformed);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    // 配列の操作と計上を確かめる。テストの失敗は panic で表す
    // （AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::base::BindingId;
    use crate::proof::closed::eval_pred_with;
    use crate::proof::steps::{Action, ActionLog, NoRecord, StepUsage, with_meter};
    use crate::types::refine::{
        Comparison, ConName, FieldRef, FloatClass, FloatWidth, Measure, Sort, TermVar,
    };
    use crate::types::scope;
    use std::collections::BTreeMap;
    use std::sync::Arc;

    /// 線形化の計上の段。Lean の `linearize` は正規化の段で走る。
    const PHASE: Phase = Phase::Normalize;

    fn int(value: i128) -> Term {
        Term::Integer(value)
    }

    fn var(index: u32) -> Term {
        Term::Var(TermVar::Bound(index))
    }

    fn text(value: &str) -> Term {
        Term::String(Arc::from(value))
    }

    fn bytes() -> Term {
        Term::BytesValue(Arc::<[u8]>::from(Vec::<u8>::new()))
    }

    fn data(name: &str, fields: Vec<Option<Term>>) -> Term {
        Term::DataValue {
            constructor: ConName::from_text(name),
            fields,
        }
    }

    fn target() -> Term {
        Term::TargetValue(scope::Target::Path(scope::Path::parse("/").unwrap()))
    }

    fn field_ref() -> FieldRef {
        FieldRef {
            owner: BindingId(1),
            constructor: BindingId(2),
            position: 0,
            result: Sort::Integer,
        }
    }

    fn field(reference: &FieldRef, receiver: Term) -> Term {
        Term::Field(reference.clone(), Box::new(receiver))
    }

    fn measure(kind: Measure, input: Term) -> Term {
        Term::Measure(kind, Box::new(input))
    }

    /// 鍵の表を十分な上限で作る。表の構築の計上はこの単位の対象ではない。
    fn key_table(terms: Vec<Term>) -> KeyTable {
        let (result, usage, _) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            KeyTable::from_keys(terms, PHASE, meter)
        });
        assert_eq!(usage.reserved, 0, "鍵の表の予約");
        match result {
            Ok(table) => table,
            Err(stop) => panic!("鍵の表を作れなかった: {stop:?}"),
        }
    }

    /// 線形化の結果。署名の戻り値の別名で、試験の補助の戻り値を読みやすくする。
    type LinearResult = Result<Option<(Vec<i128>, i128)>, ProofStop>;

    /// 線形化を走らせ、結果・使用数・成功した操作の記録を返す。
    fn run_linearize(
        limit: u64,
        keys: &KeyTable,
        term: &Term,
    ) -> (LinearResult, StepUsage, Vec<Action>) {
        let (result, usage, log) = with_meter(limit, ActionLog::default(), |meter| {
            linearize(keys, term, PHASE, meter)
        });
        (result, usage, log.actions)
    }

    /// 節の生成は一節点、長さを戻す操作は一要素として数え、番号の読み出しは
    /// 数えないことを確かめる。
    #[test]
    fn push_truncate_counts_nodes_and_elements() {
        let (result, usage, log) = with_meter(100, ActionLog::default(), |meter| {
            let mut arena = NnfArena::new();
            let truth = arena.push(NnfNode::Truth, Phase::Normalize, meter)?;
            let falsity = arena.push(NnfNode::Falsity, Phase::Normalize, meter)?;
            let conjunction = arena.push(NnfNode::And(truth, falsity), Phase::Normalize, meter)?;
            assert_eq!(arena.len(), 3, "足した三節");
            assert!(matches!(arena.get(truth), Some(NnfNode::Truth)), "0 番");
            assert!(matches!(arena.get(falsity), Some(NnfNode::Falsity)), "1 番");
            assert!(
                matches!(arena.get(conjunction), Some(NnfNode::And(left, right))
                    if *left == truth && *right == falsity),
                "2 番は子の番号を持つ"
            );
            assert!(arena.get(NnfIx(3)).is_none(), "範囲外の番号");
            arena.truncate(1, Phase::Normalize, meter)?;
            assert_eq!(arena.len(), 1, "戻した後の長さ");
            assert!(matches!(arena.get(truth), Some(NnfNode::Truth)), "残る節");
            assert!(arena.get(falsity).is_none(), "戻した節");
            assert!(arena.get(conjunction).is_none(), "戻した連言");
            Ok::<(), ProofStop>(())
        });
        assert!(matches!(result, Ok(())), "十分な上限で成功する");
        assert_eq!(usage.used, 5, "三節の生成と二要素の削除");
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert_eq!(
            log.actions,
            vec![
                Action::Work {
                    phase: Phase::Normalize,
                    op: Operation::Node,
                },
                Action::Work {
                    phase: Phase::Normalize,
                    op: Operation::Node,
                },
                Action::Work {
                    phase: Phase::Normalize,
                    op: Operation::Node,
                },
                Action::Work {
                    phase: Phase::Normalize,
                    op: Operation::Element,
                },
                Action::Work {
                    phase: Phase::Normalize,
                    op: Operation::Element,
                },
            ],
            "足す操作と戻す操作の記録"
        );
    }

    /// `R/LinearizationExamples.lean` の例を、`linearize` の入口で一件ずつ比べる。
    ///
    /// 各行の Lean の宣言名（又は `example` の式）を文字列に置き、失敗の報告に使う。
    /// 比べる入口は `Linearization.linearize` と `Linearization.keyCoefficients` であり、
    /// 証明書の検査器（`Certificate.check`・`CertificateKernel.check`）は通さない。
    /// 表の行は、定数項・重複した鍵・鍵の無い項・整数 sort を満たさない鍵・
    /// measure と欄の鍵・同じ欄番号で受け手が違う鍵を含む。
    #[test]
    fn linearize_matches_lean_examples() {
        let reference = field_ref();
        let box_five = data("Box.Make", vec![Some(int(5))]);
        let box_six = data("Box.Make", vec![Some(int(6))]);
        let empty_list = Term::ListValue(Vec::new());
        let expression = Term::Add(
            Box::new(Term::Scale(3, Box::new(var(0)))),
            Box::new(Term::Neg(Box::new(Term::Add(
                Box::new(var(1)),
                Box::new(int(7)),
            )))),
        );
        let rows = vec![
            (
                "constant",
                "LinearizationExamples の `linearize [.integer 7, .var 0] (.integer 7)`",
                vec![int(7), var(0)],
                int(7),
                Some((vec![0, 0], 7)),
            ),
            (
                "expression",
                "LinearizationExamples の `expression`（add・scale・neg）",
                vec![var(0), var(1), var(0)],
                expression,
                Some((vec![3, -1, 0], -7)),
            ),
            (
                "missing_key_empty",
                "LinearizationExamples の `linearize [] (.var 0) = none`",
                Vec::new(),
                var(0),
                None,
            ),
            (
                "missing_key_other",
                "LinearizationExamples の `keyIndex [.var 0] (.var 1) = none`",
                vec![var(0)],
                var(1),
                None,
            ),
            (
                "duplicate_key",
                "LinearizationExamples の `keyIndex [.var 0,.var 0] (.var 0) = some 0`",
                vec![var(0), var(0)],
                var(0),
                Some((vec![1, 0], 0)),
            ),
            (
                "length",
                "LinearizationExamples の `linearize [.var 0] (.var 0) = some ([1],0)`",
                vec![var(0)],
                var(0),
                Some((vec![1], 0)),
            ),
            (
                "non_integer_key",
                "LinearizationExamples の `linearize [.boolean true] (.boolean true) = some ([1],0)`",
                vec![Term::Boolean(true)],
                Term::Boolean(true),
                Some((vec![1], 0)),
            ),
            (
                "integer_min",
                "整数定数は鍵を引かず、定数項に保存する（`linearize` の `.integer` の腕）",
                Vec::new(),
                int(i128::MIN),
                Some((Vec::new(), i128::MIN)),
            ),
            (
                "measure_key",
                "LinearizationExamples の `measurements` の `.measure .listLength (.listValue [])`",
                vec![measure(Measure::ListLength, empty_list.clone())],
                measure(Measure::ListLength, empty_list),
                Some((vec![1], 0)),
            ),
            (
                "field_key",
                "LinearizationExamples の `fieldProgram`・`integerField`・`box` の `.field integerField box`",
                vec![field(&reference, box_five.clone())],
                field(&reference, box_five),
                Some((vec![1], 0)),
            ),
            (
                "field_receiver_mismatch",
                "同じ欄番号でも受け手の項が違えば、鍵の構造一致は成立しない",
                vec![field(&reference, box_six)],
                field(&reference, data("Box.Make", vec![Some(int(7))])),
                None,
            ),
            (
                "data_value_key",
                "LinearizationExamples の `nonIntegers` の `.dataValue \"C\" []` を raw の鍵にする",
                vec![data("C", Vec::new())],
                data("C", Vec::new()),
                Some((vec![1], 0)),
            ),
        ];
        for (name, lean, keys, term, expected) in rows {
            let table = key_table(keys);
            let (result, usage, _) = run_linearize(u64::MAX, &table, &term);
            assert_eq!(usage.reserved, 0, "{name}（Lean: {lean}）: 終わりの予約数");
            match expected {
                Some(expected) => match result {
                    Ok(Some(actual)) => assert_eq!(actual, expected, "{name}（Lean: {lean}）"),
                    other => panic!("{name}（Lean: {lean}）: 期待 {expected:?}、実際 {other:?}"),
                },
                None => assert_eq!(result, Ok(None), "{name}（Lean: {lean}）: 鍵が無い"),
            }
            assert!(usage.used > 0, "{name}（Lean: {lean}）: 仕事を数える");
        }

        // 長さの違う符号化を線形化の成功として受け取らない（`linearize_length` の例）。
        let table = key_table(vec![var(0)]);
        let (result, _, _) = run_linearize(u64::MAX, &table, &var(0));
        assert_eq!(result, Ok(Some((vec![1], 0))), "正しい符号化");
        assert_ne!(
            result,
            Ok(Some((Vec::new(), 0))),
            "長さ 0 の符号化を成功としない"
        );

        // Lean の `keyCoefficients` の境界を、係数の位置と長さで確かめる。
        let (result, usage, log) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            key_coefficients(3, 1, PHASE, meter)
        });
        assert_eq!(result, Ok(vec![0, 1, 0]), "位置 1 の単位係数");
        assert_eq!(usage.used, 3, "係数三つの生成");
        assert_eq!(usage.reserved, 0, "係数の生成に予約は要らない");
        assert_eq!(
            log.actions,
            vec![
                Action::Work {
                    phase: PHASE,
                    op: Operation::Element,
                },
                Action::Work {
                    phase: PHASE,
                    op: Operation::Element,
                },
                Action::Work {
                    phase: PHASE,
                    op: Operation::Element,
                },
            ],
            "係数一つごとの要素の生成"
        );
        let (result, usage, _) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            key_coefficients(0, 0, PHASE, meter)
        });
        assert_eq!(result, Ok(Vec::new()), "長さ 0 の鍵の列");
        assert_eq!(usage.used, 0, "長さ 0 では生成しない");
        let (result, _, _) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            key_coefficients(3, 3, PHASE, meter)
        });
        assert_eq!(result, Ok(vec![0, 0, 0]), "範囲外の鍵番号は零の列");
    }

    /// `Term` の 20 構成子を漏らさず、4 形は線形式へ、16 形は鍵へ写すことを確かめる。
    ///
    /// 16 形は同じ項を鍵に持つ表では単位係数 1 を返し、鍵の無い表では `Ok(None)` を
    /// 返す。後者は「鍵が無い項を係数 0 にする」弱め方を捕まえる。
    #[test]
    fn linearize_covers_all_twenty_term_forms() {
        let linear_rows = vec![
            ("integer", vec![var(0)], int(7), (vec![0], 7)),
            (
                "add",
                vec![var(0)],
                Term::Add(Box::new(var(0)), Box::new(int(3))),
                (vec![1], 3),
            ),
            (
                "neg",
                vec![var(0)],
                Term::Neg(Box::new(var(0))),
                (vec![-1], 0),
            ),
            (
                "scale",
                vec![var(0)],
                Term::Scale(5, Box::new(var(0))),
                (vec![5], 0),
            ),
        ];
        let key_forms = vec![
            ("var", var(0)),
            ("character", Term::Character('a')),
            ("float64", Term::Float64(0)),
            ("float32", Term::Float32(0)),
            (
                "decimal",
                Term::Decimal {
                    coefficient: 0,
                    scale: 0,
                },
            ),
            ("boolean", Term::Boolean(false)),
            ("unit_value", Term::Unit),
            ("string", text("")),
            ("list_value", Term::ListValue(Vec::new())),
            ("bytes_value", bytes()),
            (
                "map_value",
                Term::MapValue {
                    keys: Vec::new(),
                    values: Vec::new(),
                },
            ),
            ("set_value", Term::SetValue(Vec::new())),
            ("data_value", data("C", Vec::new())),
            ("target_value", target()),
            ("field", field(&field_ref(), int(5))),
            (
                "measure",
                measure(Measure::ListLength, Term::ListValue(Vec::new())),
            ),
        ];
        assert_eq!(linear_rows.len(), 4, "線形式へ写す 4 形");
        assert_eq!(key_forms.len(), 16, "鍵として引く 16 形");

        for (name, keys, term, expected) in linear_rows {
            let table = key_table(keys);
            let (result, usage, _) = run_linearize(u64::MAX, &table, &term);
            assert_eq!(result, Ok(Some(expected)), "{name}: 線形式へ写す");
            assert!(usage.used > 0, "{name}: 仕事を数える");
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
        }

        for (name, term) in key_forms {
            let table = key_table(vec![term.clone()]);
            let (result, usage, _) = run_linearize(u64::MAX, &table, &term);
            assert_eq!(
                result,
                Ok(Some((vec![1], 0))),
                "{name}: 登録した鍵の単位係数"
            );
            assert!(usage.used > 0, "{name}: 仕事を数える");
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");

            let empty = key_table(Vec::new());
            let (result, usage, _) = run_linearize(u64::MAX, &empty, &term);
            assert_eq!(
                result,
                Ok(None),
                "{name}: 鍵が無ければ線形化しない（係数 0 にしない）"
            );
            assert!(usage.used > 0, "{name}: 鍵の引きも数える");
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
        }
    }

    /// 保存幅の外の係数は `CoefficientRepresentation` で止め、steps の超過と混ぜない。
    ///
    /// 上限を 0 にした実行が `StepsExhausted` を返すことも確かめ、二つの理由を区別する。
    /// 上限を一つずつ増やしたときの成功した操作の記録は、十分な上限の記録の接頭辞と
    /// 一致し、予約は残らない（Lean の `execute` と同じ停止の接頭辞）。
    #[test]
    fn linearize_reports_representation() {
        let rows = vec![
            (
                "neg_min_bound",
                Vec::new(),
                Term::Neg(Box::new(int(i128::MIN))),
            ),
            (
                "scale_max_bound",
                Vec::new(),
                Term::Scale(2, Box::new(int(i128::MAX))),
            ),
            (
                "add_max_bound",
                Vec::new(),
                Term::Add(Box::new(int(i128::MAX)), Box::new(int(1))),
            ),
            (
                "add_max_coefficient",
                vec![var(0)],
                Term::Add(
                    Box::new(Term::Scale(i128::MAX, Box::new(var(0)))),
                    Box::new(Term::Scale(i128::MAX, Box::new(var(0)))),
                ),
            ),
            (
                "neg_min_coefficient",
                vec![var(0)],
                Term::Neg(Box::new(Term::Scale(i128::MIN, Box::new(var(0))))),
            ),
            (
                "scale_min_coefficient",
                vec![var(0)],
                Term::Scale(-1, Box::new(Term::Scale(i128::MIN, Box::new(var(0))))),
            ),
        ];
        for (name, keys, term) in rows {
            let table = key_table(keys);
            let (result, usage, _) = run_linearize(u64::MAX, &table, &term);
            assert_eq!(
                result,
                Err(ProofStop::CoefficientRepresentation),
                "{name}: 保存幅の外は表現の失敗"
            );
            assert_eq!(usage.reserved, 0, "{name}: 終わりの予約数");
        }

        let table = key_table(vec![var(0)]);
        let overflowing = Term::Add(
            Box::new(Term::Scale(i128::MAX, Box::new(var(0)))),
            Box::new(Term::Scale(i128::MAX, Box::new(var(0)))),
        );
        let (result, usage, log) = run_linearize(0, &table, &overflowing);
        assert_eq!(
            result,
            Err(ProofStop::StepsExhausted),
            "上限 0 は表現の失敗と区別する"
        );
        assert_eq!(usage.used, 0, "上限 0 では一操作も成功しない");
        assert_eq!(usage.reserved, 0, "予約は無い");
        assert!(log.is_empty(), "成功した操作は無い");

        let term = Term::Add(Box::new(int(1)), Box::new(int(2)));
        let (full_result, full_usage, full_log) = run_linearize(u64::MAX, &table, &term);
        assert_eq!(full_result, Ok(Some((vec![0], 3))), "十分な上限の結果");
        assert_eq!(full_usage.reserved, 0, "十分な上限の予約");
        let full_used = full_usage.used;
        assert_eq!(
            u64::try_from(full_log.len()).unwrap(),
            full_used,
            "記録の長さは成功した操作の数"
        );
        for limit in 0..full_used {
            let (result, usage, log) = run_linearize(limit, &table, &term);
            assert_eq!(
                result,
                Err(ProofStop::StepsExhausted),
                "上限 {limit}: 止まる"
            );
            assert_eq!(usage.used, limit, "上限 {limit}: 成功した操作の数");
            assert_eq!(usage.reserved, 0, "上限 {limit}: 予約は無い");
            let prefix = usize::try_from(limit).unwrap();
            assert_eq!(
                log.as_slice(),
                &full_log[..prefix],
                "上限 {limit}: 成功した操作の接頭辞"
            );
        }
        let (result, usage, log) = run_linearize(full_used, &table, &term);
        assert_eq!(result, full_result, "ちょうどの上限で成功する");
        assert_eq!(usage.used, full_usage.used, "ちょうどの上限の使用数");
        assert_eq!(usage.reserved, full_usage.reserved, "ちょうどの上限の予約");
        assert_eq!(log, full_log, "ちょうどの上限の操作の記録");
    }

    /// 左へ入れ子にした `Add` の深い項を、Rust のスタックを積まずに辿ることを確かめる。
    #[test]
    fn linearize_walks_deep_add_without_recursion() {
        let depth = 100_000u32;
        let mut term = int(0);
        for _ in 0..depth {
            term = Term::Add(Box::new(term), Box::new(int(1)));
        }
        let table = key_table(Vec::new());
        let (result, usage, _) = run_linearize(u64::MAX, &table, &term);
        assert_eq!(
            result,
            Ok(Some((Vec::new(), i128::from(depth)))),
            "深い加算の定数項"
        );
        assert!(
            usage.used >= u64::from(depth),
            "項の節の数以上の操作を数える"
        );
        assert_eq!(usage.reserved, 0, "終わりの予約数");
    }

    // 正規化の試験。比べる入口は `normalize` であり、証明書の検査器
    // （`Certificate.check`・`CertificateKernel.check`）は通さない。

    /// 期待する否定標準形の木。Lean の `NNF` と同じ 6 形を持ち、配列の番号を使わない。
    #[derive(Clone, PartialEq, Eq, Debug)]
    enum ExpectedNnf {
        Truth,
        Falsity,
        Linear(Linear),
        Literal { atom: Pred, negative: bool },
        And(Box<ExpectedNnf>, Box<ExpectedNnf>),
        Or(Box<ExpectedNnf>, Box<ExpectedNnf>),
    }

    fn linear(coefficients: Vec<i128>, bound: i128) -> ExpectedNnf {
        ExpectedNnf::Linear(Linear {
            coefficients,
            bound,
        })
    }

    fn conjunction(left: ExpectedNnf, right: ExpectedNnf) -> ExpectedNnf {
        ExpectedNnf::And(Box::new(left), Box::new(right))
    }

    fn disjunction(left: ExpectedNnf, right: ExpectedNnf) -> ExpectedNnf {
        ExpectedNnf::Or(Box::new(left), Box::new(right))
    }

    fn literal(atom: &Pred, negative: bool) -> ExpectedNnf {
        ExpectedNnf::Literal {
            atom: atom.clone(),
            negative,
        }
    }

    fn expected_size(expected: &ExpectedNnf) -> u32 {
        match expected {
            ExpectedNnf::Truth
            | ExpectedNnf::Falsity
            | ExpectedNnf::Linear(_)
            | ExpectedNnf::Literal { .. } => 1,
            ExpectedNnf::And(left, right) | ExpectedNnf::Or(left, right) => {
                1 + expected_size(left) + expected_size(right)
            }
        }
    }

    /// 配列の節が期待の木と一致するか。番号をたどって子も比べる。
    fn nnf_matches(arena: &NnfArena, ix: NnfIx, expected: &ExpectedNnf) -> bool {
        match expected {
            ExpectedNnf::Truth => matches!(arena.get(ix), Some(NnfNode::Truth)),
            ExpectedNnf::Falsity => matches!(arena.get(ix), Some(NnfNode::Falsity)),
            ExpectedNnf::Linear(want) => {
                matches!(arena.get(ix), Some(NnfNode::Linear(actual)) if actual == want)
            }
            ExpectedNnf::Literal { atom, negative } => matches!(
                arena.get(ix),
                Some(NnfNode::Literal {
                    atom: actual,
                    negative: actual_negative,
                }) if actual == atom && actual_negative == negative
            ),
            ExpectedNnf::And(left, right) => match arena.get(ix) {
                Some(NnfNode::And(actual_left, actual_right)) => {
                    nnf_matches(arena, *actual_left, left)
                        && nnf_matches(arena, *actual_right, right)
                }
                _ => false,
            },
            ExpectedNnf::Or(left, right) => match arena.get(ix) {
                Some(NnfNode::Or(actual_left, actual_right)) => {
                    nnf_matches(arena, *actual_left, left)
                        && nnf_matches(arena, *actual_right, right)
                }
                _ => false,
            },
        }
    }

    fn conj(left: Pred, right: Pred) -> Pred {
        Pred::And(Box::new(left), Box::new(right))
    }

    fn disj(left: Pred, right: Pred) -> Pred {
        Pred::Or(Box::new(left), Box::new(right))
    }

    fn negate(pred: Pred) -> Pred {
        Pred::Not(Box::new(pred))
    }

    fn scalar_atom() -> Pred {
        Pred::Compare {
            sort: Sort::Float64,
            op: Comparison::Lt,
            left: Term::Float64(0x7ff8_0000_0000_0000),
            right: Term::Float64(0),
        }
    }

    fn category_atom() -> Pred {
        Pred::FloatClass {
            width: FloatWidth::Binary64,
            class: FloatClass::NegativeZero,
            value: Term::Float64(0x8000_0000_0000_0000),
        }
    }

    fn decimal_atom() -> Pred {
        Pred::DecimalRepresented(Term::Decimal {
            coefficient: 123,
            scale: 2,
        })
    }

    fn characters_atom() -> Pred {
        Pred::CharactersIn {
            text: text("abc"),
            lo: 'a',
            hi: 'z',
        }
    }

    fn membership_atom() -> Pred {
        Pred::Member {
            kind: scope::Kind::Path,
            value: var(0),
            range: scope::Range::Top,
        }
    }

    fn constructor_atom() -> Pred {
        Pred::ConstructorIs {
            value: data("C", Vec::new()),
            constructor: ConName::from_text("C"),
        }
    }

    fn below_one_atom() -> Pred {
        Pred::Lt(var(0), int(1))
    }

    fn different_three_atom() -> Pred {
        negate(Pred::Eq(var(0), int(3)))
    }

    /// 正規化を走らせ、結果・使用数・成功した操作の記録・配列を返す。
    fn run_normalize(
        limit: u64,
        keys: &KeyTable,
        pred: &Pred,
        negative: bool,
    ) -> (
        Result<Option<NnfIx>, ProofStop>,
        StepUsage,
        Vec<Action>,
        NnfArena,
    ) {
        let mut arena = NnfArena::new();
        let (result, usage, log) = with_meter(limit, ActionLog::default(), |meter| {
            normalize(keys, pred, negative, &mut arena, PHASE, meter)
        });
        (result, usage, log.actions, arena)
    }

    fn scale(coefficient: i128, key: Term) -> Term {
        Term::Scale(coefficient, Box::new(key))
    }

    fn add(left: Term, right: Term) -> Term {
        Term::Add(Box::new(left), Box::new(right))
    }

    fn le(left: Term, right: Term) -> Pred {
        Pred::Le(left, right)
    }

    fn linear_form(coefficients: Vec<i128>, bound: i128) -> Linear {
        Linear {
            coefficients,
            bound,
        }
    }

    /// 線形式の述語への写しを走らせ、結果・使用数・成功した操作の記録を返す。
    fn run_linear_to_pred(
        limit: u64,
        keys: &KeyTable,
        line: &Linear,
    ) -> (Result<Pred, ProofStop>, StepUsage, Vec<Action>) {
        let (result, usage, log) = with_meter(limit, ActionLog::default(), |meter| {
            linear_to_pred(keys, line, PHASE, meter)
        });
        (result, usage, log.actions)
    }

    /// 否定標準形の述語への写しを走らせ、結果・使用数・成功した操作の記録を返す。
    fn run_nnf_to_pred(
        limit: u64,
        keys: &KeyTable,
        arena: &NnfArena,
        ix: NnfIx,
    ) -> (Result<Pred, ProofStop>, StepUsage, Vec<Action>) {
        let (result, usage, log) = with_meter(limit, ActionLog::default(), |meter| {
            nnf_to_pred(keys, arena, ix, PHASE, meter)
        });
        (result, usage, log.actions)
    }

    /// 閉じた述語を Lean の `Pred.evalClosed` と同じ入口で評価し、三値の結果を返す。
    fn run_closed_eval(pred: &Pred) -> Option<bool> {
        with_meter(u64::MAX, NoRecord, |meter| {
            eval_pred_with(pred, &[], Phase::Search, meter)
        })
        .0
        .unwrap()
    }

    /// 節の並びを配列に置く。子を先に並べた並びを受け取る。
    fn nnf_arena(nodes: Vec<NnfNode>) -> NnfArena {
        let (result, usage, _) = with_meter(u64::MAX, ActionLog::default(), |meter| {
            let mut arena = NnfArena::new();
            for node in nodes {
                arena.push(node, PHASE, meter)?;
            }
            Ok::<NnfArena, ProofStop>(arena)
        });
        assert_eq!(usage.reserved, 0, "節の配列の予約");
        match result {
            Ok(arena) => arena,
            Err(stop) => panic!("節の配列を作れなかった: {stop:?}"),
        }
    }

    /// 述語を正規化してから述語へ写し、結果と写しの使用数を返す。
    fn normalize_then_to_pred(
        keys: &KeyTable,
        pred: &Pred,
        negative: bool,
    ) -> (Result<Pred, ProofStop>, StepUsage) {
        let (result, _, _, arena) = run_normalize(u64::MAX, keys, pred, negative);
        let ix = match result {
            Ok(Some(ix)) => ix,
            other => panic!("正規化できなかった: {other:?}"),
        };
        let (converted, usage, _) = run_nnf_to_pred(u64::MAX, keys, &arena, ix);
        (converted, usage)
    }

    /// 一つの期待を確かめる。成功なら木と節の数、仕事の計上、予約を確かめる。
    fn check_normalized(
        keys: &KeyTable,
        pred: &Pred,
        negative: bool,
        expected: &ExpectedNnf,
        name: &str,
        lean: &str,
    ) {
        let (result, usage, _, arena) = run_normalize(u64::MAX, keys, pred, negative);
        assert_eq!(usage.reserved, 0, "{name}（Lean: {lean}）: 終わりの予約数");
        assert!(usage.used > 0, "{name}（Lean: {lean}）: 仕事を数える");
        match result {
            Ok(Some(ix)) => {
                assert!(
                    nnf_matches(&arena, ix, expected),
                    "{name}（Lean: {lean}）: 期待 {expected:?}、実際 {:?}",
                    arena.get(ix)
                );
                assert_eq!(
                    arena.len(),
                    expected_size(expected),
                    "{name}（Lean: {lean}）: 作った節の数"
                );
            }
            other => panic!("{name}（Lean: {lean}）: 期待する節、実際 {other:?}"),
        }
    }

    /// 線形化できない比較が `Ok(None)` で断られることを確かめる。
    fn check_rejected(keys: &KeyTable, pred: &Pred, negative: bool, name: &str, lean: &str) {
        let (result, usage, _, _) = run_normalize(u64::MAX, keys, pred, negative);
        assert_eq!(
            result,
            Ok(None),
            "{name}（Lean: {lean}）: 線形化できない比較は成功にしない"
        );
        assert_eq!(usage.reserved, 0, "{name}（Lean: {lean}）: 終わりの予約数");
        assert!(usage.used > 0, "{name}（Lean: {lean}）: 仕事を数える");
    }

    struct NormalizeRow {
        name: &'static str,
        lean: &'static str,
        pred: Pred,
        negative: bool,
        expected: ExpectedNnf,
    }

    /// `R/LogicNormalizationExamples.lean` の `cases28` と、その後の `example` を
    /// `normalize` の入口で一件ずつ比べる。
    ///
    /// 各行の Lean の宣言名は `LogicNormalizationExamples.cases28`（原子の行は同じ表の
    /// 原子の行）と、`example` の式である。比べる入口は `normalize` であり、証明書の
    /// 検査器は通さない。表は定数の極性、等号・不等号の境界、6 原子の符号、
    /// De Morgan、`Not` の二重反転、線形化できない鍵を含む。
    #[test]
    fn normalize_matches_lean_examples() {
        let keys = key_table(vec![var(0)]);
        let below = below_one_atom();
        let different = different_three_atom();

        let mut rows: Vec<NormalizeRow> = vec![
            NormalizeRow {
                name: "truth_positive",
                lean: "LogicNormalizationExamples.cases28 の (.truth, false)",
                pred: Pred::True,
                negative: false,
                expected: ExpectedNnf::Truth,
            },
            NormalizeRow {
                name: "truth_negative",
                lean: "LogicNormalizationExamples.cases28 の (.truth, true)",
                pred: Pred::True,
                negative: true,
                expected: ExpectedNnf::Falsity,
            },
            NormalizeRow {
                name: "falsity_positive",
                lean: "LogicNormalizationExamples.cases28 の (.falsity, false)",
                pred: Pred::False,
                negative: false,
                expected: ExpectedNnf::Falsity,
            },
            NormalizeRow {
                name: "falsity_negative",
                lean: "LogicNormalizationExamples.cases28 の (.falsity, true)",
                pred: Pred::False,
                negative: true,
                expected: ExpectedNnf::Truth,
            },
            NormalizeRow {
                name: "eq_positive",
                lean: "LogicNormalizationExamples.cases28 の (.eq (.var 0) (.integer 2), false)",
                pred: Pred::Eq(var(0), int(2)),
                negative: false,
                expected: conjunction(linear(vec![1], 2), linear(vec![-1], -2)),
            },
            NormalizeRow {
                name: "eq_negative",
                lean: "LogicNormalizationExamples.cases28 の (.eq (.var 0) (.integer 2), true)",
                pred: Pred::Eq(var(0), int(2)),
                negative: true,
                expected: disjunction(linear(vec![1], 1), linear(vec![-1], -3)),
            },
            NormalizeRow {
                name: "le_positive",
                lean: "LogicNormalizationExamples.cases28 の (.le (.var 0) (.integer 2), false)",
                pred: Pred::Le(var(0), int(2)),
                negative: false,
                expected: linear(vec![1], 2),
            },
            NormalizeRow {
                name: "le_negative",
                lean: "LogicNormalizationExamples.cases28 の (.le (.var 0) (.integer 2), true)",
                pred: Pred::Le(var(0), int(2)),
                negative: true,
                expected: linear(vec![-1], -3),
            },
            NormalizeRow {
                name: "lt_positive",
                lean: "LogicNormalizationExamples.cases28 の (.lt (.var 0) (.integer 2), false)",
                pred: Pred::Lt(var(0), int(2)),
                negative: false,
                expected: linear(vec![1], 1),
            },
            NormalizeRow {
                name: "lt_negative",
                lean: "LogicNormalizationExamples.cases28 の (.lt (.var 0) (.integer 2), true)",
                pred: Pred::Lt(var(0), int(2)),
                negative: true,
                expected: linear(vec![-1], -2),
            },
        ];

        for (label, atom) in [
            ("compare", scalar_atom()),
            ("float_class", category_atom()),
            ("decimal", decimal_atom()),
            ("characters", characters_atom()),
            ("member", membership_atom()),
            ("constructor", constructor_atom()),
        ] {
            for negative in [false, true] {
                rows.push(NormalizeRow {
                    name: label,
                    lean: "LogicNormalizationExamples.cases28 の原子の行",
                    pred: atom.clone(),
                    negative,
                    expected: literal(&atom, negative),
                });
            }
        }

        rows.push(NormalizeRow {
            name: "and_positive",
            lean: "LogicNormalizationExamples.cases28 の (.and belowOne differentThree, false)",
            pred: conj(below.clone(), different.clone()),
            negative: false,
            expected: conjunction(
                linear(vec![1], 0),
                disjunction(linear(vec![1], 2), linear(vec![-1], -4)),
            ),
        });
        rows.push(NormalizeRow {
            name: "and_negative",
            lean: "LogicNormalizationExamples.cases28 の (.and belowOne differentThree, true)",
            pred: conj(below.clone(), different.clone()),
            negative: true,
            expected: disjunction(
                linear(vec![-1], -1),
                conjunction(linear(vec![1], 3), linear(vec![-1], -3)),
            ),
        });
        rows.push(NormalizeRow {
            name: "or_positive",
            lean: "LogicNormalizationExamples.cases28 の (.or belowOne differentThree, false)",
            pred: disj(below.clone(), different.clone()),
            negative: false,
            expected: disjunction(
                linear(vec![1], 0),
                disjunction(linear(vec![1], 2), linear(vec![-1], -4)),
            ),
        });
        rows.push(NormalizeRow {
            name: "or_negative",
            lean: "LogicNormalizationExamples.cases28 の (.or belowOne differentThree, true)",
            pred: disj(below.clone(), different.clone()),
            negative: true,
            expected: conjunction(
                linear(vec![-1], -1),
                conjunction(linear(vec![1], 3), linear(vec![-1], -3)),
            ),
        });

        let membership = membership_atom();
        rows.push(NormalizeRow {
            name: "not_positive",
            lean: "LogicNormalizationExamples.cases28 の (.not membership, false)",
            pred: negate(membership.clone()),
            negative: false,
            expected: literal(&membership, true),
        });
        rows.push(NormalizeRow {
            name: "not_negative",
            lean: "LogicNormalizationExamples.cases28 の (.not membership, true)",
            pred: negate(membership.clone()),
            negative: true,
            expected: literal(&membership, false),
        });

        assert_eq!(rows.len(), 28, "Lean の cases28 の行数");
        for row in &rows {
            check_normalized(
                &keys,
                &row.pred,
                row.negative,
                &row.expected,
                row.name,
                row.lean,
            );
        }

        // `Not` と De Morgan を同時に読む example（LogicNormalizationExamples.lean 62〜64 行）。
        check_normalized(
            &keys,
            &negate(conj(below.clone(), different)),
            false,
            &disjunction(
                linear(vec![-1], -1),
                conjunction(linear(vec![1], 3), linear(vec![-1], -3)),
            ),
            "not_and_de_morgan",
            "LogicNormalizationExamples.lean の 62〜64 行目の example",
        );

        // 連言の二つの葉を同じ鍵の整数環境で読む example（75〜81 行）。
        check_normalized(
            &keys,
            &conj(Pred::Le(var(0), int(2)), Pred::Le(int(1), var(0))),
            false,
            &conjunction(linear(vec![1], 2), linear(vec![-1], -1)),
            "bounds",
            "LogicNormalizationExamples.lean の 75〜81 行目の example",
        );

        // 二つの鍵を持つ affine の example（107〜110 行）。
        let affine_keys = key_table(vec![var(0), var(1)]);
        check_normalized(
            &affine_keys,
            &Pred::Eq(Term::Add(Box::new(var(0)), Box::new(int(1))), var(1)),
            false,
            &conjunction(linear(vec![1, -1], -1), linear(vec![-1, 1], 1)),
            "affine",
            "LogicNormalizationExamples.lean の 107〜110 行目の affinePredicate",
        );

        // 未観測の対象の原子を定数へ変えない（98〜101 行）。
        let empty = key_table(Vec::new());
        let unobserved = membership_atom();
        check_normalized(
            &empty,
            &unobserved,
            false,
            &literal(&unobserved, false),
            "unobserved_member",
            "LogicNormalizationExamples.lean の 98〜101 行目の example",
        );

        // 既知の変数なら成功し、同じ比較の未知鍵なら拒否する（104〜105 行）。
        let unknown = Pred::Lt(var(0), int(2));
        check_normalized(
            &keys,
            &unknown,
            false,
            &linear(vec![1], 1),
            "known_key_lt",
            "LogicNormalizationExamples.lean の 104〜105 行目の example",
        );
        check_rejected(
            &empty,
            &unknown,
            false,
            "unknown_key_lt",
            "LogicNormalizationExamples.lean の 104〜105 行目の example",
        );
    }

    struct CoverageRow {
        label: &'static str,
        pred: Pred,
        negative: bool,
        expected: ExpectedNnf,
    }

    /// `Pred` の 14 構成子を両方の極性で正規化し、28 場合を漏らさず確かめる。
    ///
    /// 原子は内容と符号を保ち、負の `Compare` を `Ge` へ書き換えない。線形化できない
    /// 比較は `Ok(None)` で断り、`Truth` に置き換えない。`Not` の鎖は極性だけを反転する。
    /// 計上は操作の直前に行い、上限が尽きたら成功した操作の接頭辞のまま止まる。
    #[test]
    fn normalize_covers_twenty_eight_cases() {
        let keys = key_table(vec![var(0), var(1)]);
        let eq_pred = Pred::Eq(var(1), int(7));
        let le_pred = Pred::Le(var(1), int(7));
        let lt_pred = Pred::Lt(var(1), int(7));
        let compare = scalar_atom();
        let category = category_atom();
        let decimal = decimal_atom();
        let characters = characters_atom();
        let membership = membership_atom();
        let constructor = constructor_atom();
        let and_pred = conj(lt_pred.clone(), negate(Pred::Eq(var(1), int(3))));
        let or_pred = disj(lt_pred.clone(), negate(Pred::Eq(var(1), int(3))));
        let not_pred = negate(Pred::Eq(var(1), int(3)));

        let mut rows = Vec::new();
        for (label, pred, positive, negative) in [
            (
                "truth",
                Pred::True,
                ExpectedNnf::Truth,
                ExpectedNnf::Falsity,
            ),
            (
                "falsity",
                Pred::False,
                ExpectedNnf::Falsity,
                ExpectedNnf::Truth,
            ),
            (
                "eq",
                eq_pred.clone(),
                conjunction(linear(vec![0, 1], 7), linear(vec![0, -1], -7)),
                disjunction(linear(vec![0, 1], 6), linear(vec![0, -1], -8)),
            ),
            (
                "le",
                le_pred.clone(),
                linear(vec![0, 1], 7),
                linear(vec![0, -1], -8),
            ),
            (
                "lt",
                lt_pred.clone(),
                linear(vec![0, 1], 6),
                linear(vec![0, -1], -7),
            ),
            (
                "compare",
                compare.clone(),
                literal(&compare, false),
                literal(&compare, true),
            ),
            (
                "float_class",
                category.clone(),
                literal(&category, false),
                literal(&category, true),
            ),
            (
                "decimal",
                decimal.clone(),
                literal(&decimal, false),
                literal(&decimal, true),
            ),
            (
                "characters",
                characters.clone(),
                literal(&characters, false),
                literal(&characters, true),
            ),
            (
                "member",
                membership.clone(),
                literal(&membership, false),
                literal(&membership, true),
            ),
            (
                "constructor",
                constructor.clone(),
                literal(&constructor, false),
                literal(&constructor, true),
            ),
            (
                "and",
                and_pred.clone(),
                conjunction(
                    linear(vec![0, 1], 6),
                    disjunction(linear(vec![0, 1], 2), linear(vec![0, -1], -4)),
                ),
                disjunction(
                    linear(vec![0, -1], -7),
                    conjunction(linear(vec![0, 1], 3), linear(vec![0, -1], -3)),
                ),
            ),
            (
                "or",
                or_pred.clone(),
                disjunction(
                    linear(vec![0, 1], 6),
                    disjunction(linear(vec![0, 1], 2), linear(vec![0, -1], -4)),
                ),
                conjunction(
                    linear(vec![0, -1], -7),
                    conjunction(linear(vec![0, 1], 3), linear(vec![0, -1], -3)),
                ),
            ),
            (
                "not",
                not_pred.clone(),
                disjunction(linear(vec![0, 1], 2), linear(vec![0, -1], -4)),
                conjunction(linear(vec![0, 1], 3), linear(vec![0, -1], -3)),
            ),
        ] {
            rows.push(CoverageRow {
                label,
                pred: pred.clone(),
                negative: false,
                expected: positive,
            });
            rows.push(CoverageRow {
                label,
                pred,
                negative: true,
                expected: negative,
            });
        }
        assert_eq!(rows.len(), 28, "14 構成子 × 2 極性");

        let mut counts: BTreeMap<&'static str, u32> = BTreeMap::new();
        for row in &rows {
            *counts.entry(row.label).or_insert(0) += 1;
            check_normalized(
                &keys,
                &row.pred,
                row.negative,
                &row.expected,
                row.label,
                "Pred の 14 構成子 × 2 極性の表",
            );
        }
        assert_eq!(counts.len(), 14, "14 構成子を全て訪ねる");
        for label in [
            "truth",
            "falsity",
            "eq",
            "le",
            "lt",
            "compare",
            "float_class",
            "decimal",
            "characters",
            "member",
            "constructor",
            "and",
            "or",
            "not",
        ] {
            assert_eq!(counts.get(label), Some(&2), "{label} を両方の極性で訪ねる");
        }

        // 線形化できない等号・不等号は、両方の極性で `Ok(None)` にする。
        let empty = key_table(Vec::new());
        for (label, pred) in [
            ("eq", Pred::Eq(var(1), int(7))),
            ("le", Pred::Le(var(1), int(7))),
            ("lt", Pred::Lt(var(1), int(7))),
        ] {
            check_rejected(&empty, &pred, false, label, "線形化できない比較の拒否");
            check_rejected(&empty, &pred, true, label, "線形化できない比較の拒否");
        }

        // `Not` の鎖は極性だけを反転し、二重・三重の否定を正しく写す。
        let double = negate(negate(lt_pred.clone()));
        check_normalized(
            &keys,
            &double,
            false,
            &linear(vec![0, 1], 6),
            "double_negation",
            "Pred の 14 構成子 × 2 極性の表",
        );
        check_normalized(
            &keys,
            &negate(double),
            false,
            &linear(vec![0, -1], -7),
            "triple_negation",
            "Pred の 14 構成子 × 2 極性の表",
        );

        // 保存幅の外の上端は表現の失敗で止め、巻き戻して成功にしない。
        let overflow = Pred::Le(int(i128::MIN), int(0));
        let (result, usage, _, _) = run_normalize(u64::MAX, &empty, &overflow, false);
        assert_eq!(
            result,
            Err(ProofStop::CoefficientRepresentation),
            "上端 `0 - i128::MIN` は保存幅の外"
        );
        assert_eq!(usage.reserved, 0, "表現の失敗の予約数");

        // 計上は操作の直前に行う。上限を一つずつ下げ、成功した操作の記録が
        // 十分な上限の記録の接頭辞になり、予約が残らないことを確かめる。
        let prefix_pred = Pred::Lt(var(1), int(7));
        let (full_result, full_usage, full_log, _) =
            run_normalize(u64::MAX, &keys, &prefix_pred, false);
        assert_eq!(full_result, Ok(Some(NnfIx(0))), "十分な上限の結果");
        assert_eq!(full_usage.reserved, 0, "十分な上限の予約");
        let full_used = u64::try_from(full_log.len()).unwrap();
        assert_eq!(full_used, full_usage.used, "記録の長さは成功した操作の数");
        for limit in 0..full_used {
            let (result, usage, log, _) = run_normalize(limit, &keys, &prefix_pred, false);
            assert_eq!(
                result,
                Err(ProofStop::StepsExhausted),
                "上限 {limit}: 止まる"
            );
            assert_eq!(usage.used, limit, "上限 {limit}: 成功した操作の数");
            assert_eq!(usage.reserved, 0, "上限 {limit}: 予約は無い");
            let prefix = usize::try_from(limit).unwrap();
            assert_eq!(
                log.as_slice(),
                &full_log[..prefix],
                "上限 {limit}: 成功した操作の接頭辞"
            );
        }
        let (result, usage, log, _) = run_normalize(full_used, &keys, &prefix_pred, false);
        assert_eq!(result, full_result, "ちょうどの上限で成功する");
        assert_eq!(usage.used, full_usage.used, "ちょうどの上限の使用数");
        assert_eq!(usage.reserved, 0, "ちょうどの上限の予約");
        assert_eq!(log, full_log, "ちょうどの上限の操作の記録");
    }

    /// `Not` の段数。gc-stress では小さくする（07-03「Long-running targets and policy self-tests」）。
    fn deep_not_count() -> u32 {
        if cfg!(feature = "gc-stress") {
            10_000
        } else {
            1_000_000
        }
    }

    /// `Not` を 1,000,000 段（gc-stress では 10,000 段）重ねた述語を、
    /// Rust のスタックを積まずに正規化することを確かめる。
    ///
    /// 上限は `u64::MAX` にし、使用数が入力の述語の節の数以上であることを確かめる
    /// （入口で止まった実行を成功としない）。
    #[test]
    #[ignore = "long: 1,000,000 段の Not の正規化"]
    fn deep_negation_is_normalized_without_recursion() {
        let depth = deep_not_count();
        let mut pred = Pred::True;
        for _ in 0..depth {
            pred = Pred::Not(Box::new(pred));
        }
        let keys = key_table(Vec::new());
        let (result, usage, _, arena) = run_normalize(u64::MAX, &keys, &pred, false);
        assert_eq!(result, Ok(Some(NnfIx(0))), "深い Not の結果");
        assert_eq!(arena.len(), 1, "作った節は根だけ");
        assert!(
            matches!(arena.get(NnfIx(0)), Some(NnfNode::Truth)),
            "偶数段の Not は真"
        );
        assert!(
            usage.used > u64::from(depth),
            "入力の述語の節の数以上を数える"
        );
        assert_eq!(usage.reserved, 0, "終わりの予約数");

        // 深い `Add` を持つ比較も `normalize_bound` と `linearize` を通す。
        let mut deep_term = int(0);
        for _ in 0..depth {
            deep_term = add(deep_term, int(1));
        }
        let deep_le = le(deep_term, int(0));
        let (result, deep_usage, _, arena) = run_normalize(u64::MAX, &keys, &deep_le, false);
        assert!(matches!(result, Ok(Some(_))), "深い Add を持つ比較の正規化");
        assert!(
            deep_usage.used >= u64::from(depth),
            "深い Add を持つ比較の使用数"
        );
        assert_eq!(deep_usage.reserved, 0, "深い Add を持つ比較の予約数");
        drop(arena);
        drop(deep_le);

        // 長い `And` の鎖を正規化し、否定標準形から述語へ戻す。
        let mut and_pred = Pred::True;
        for _ in 0..depth {
            and_pred = Pred::And(Box::new(and_pred), Box::new(Pred::True));
        }
        let (result, and_usage, _, arena) = run_normalize(u64::MAX, &keys, &and_pred, false);
        let root = match result {
            Ok(Some(root)) => root,
            other => panic!("長い And の鎖を正規化できなかった: {other:?}"),
        };
        assert!(
            and_usage.used >= u64::from(depth),
            "長い And の鎖の正規化の使用数"
        );
        let (back, back_usage, _) = run_nnf_to_pred(u64::MAX, &keys, &arena, root);
        let back = back.unwrap();
        let mut and_depth = 0_u64;
        let mut node = &back;
        while let Pred::And(left, _) = node {
            and_depth += 1;
            node = left.as_ref();
        }
        assert_eq!(and_depth, u64::from(depth), "述語へ戻した And の段数");
        assert!(
            back_usage.used >= u64::from(depth),
            "長い And の鎖の述語への写しの使用数"
        );
        drop(back);
        drop(arena);
        drop(and_pred);

        drop(pred);
    }

    struct LinearToPredRow {
        name: &'static str,
        lean: &'static str,
        keys: Vec<Term>,
        line: Linear,
        expected: Pred,
    }

    struct NnfToPredRow {
        name: &'static str,
        lean: &'static str,
        keys: Vec<Term>,
        nodes: Vec<NnfNode>,
        root: NnfIx,
        expected: Pred,
    }

    /// Lean の `linearTerm`・`Linear.toPred`・`NNF.toPred` の符号化を、表の形で
    /// 一件ずつ比べる。
    ///
    /// 比べる入口は Lean の定義そのもの（`LinearSyntax.linearTerm`・
    /// `LinearSyntax.Linear.toPred`・`CertificateSyntax.NNF.toPred`）であり、証明書の
    /// 検査器（`Certificate.check`・`CertificateKernel.check`）は通さない。線形の行は
    /// `LinearizationExamples.lean` の `toPred` の例と `Linear.toPred` の腕を写し、
    /// NNF の行は `LogicNormalizationExamples.lean` の `cases28` の出力と
    /// `NNF.toPred` の各腕を写す。
    ///
    /// 表は、係数 0 の項を省かないこと、係数の列と鍵の列の長さが違っても Lean の
    /// `linearTerm` と同じく短い方で打ち切ること、原子の否定を `Not` にすること、
    /// 複合の鍵を複製しても内容を落とさないことを含む。
    #[test]
    fn to_pred_matches_lean_encoding() {
        let box_five = data("Box.Make", vec![Some(int(5))]);
        let linear_rows = vec![
            LinearToPredRow {
                name: "zero_coefficient_kept",
                lean: "LinearSyntax.linearTerm・LinearSyntax.Linear.toPred、LinearizationExamples.lean の (Linear.mk [3,-1,0] 7).toPred [.var 0,.var 1,.var 0]",
                keys: vec![var(0), var(1), var(0)],
                line: linear_form(vec![3, -1, 0], 7),
                expected: le(
                    add(
                        scale(3, var(0)),
                        add(scale(-1, var(1)), add(scale(0, var(0)), int(0))),
                    ),
                    int(7),
                ),
            },
            LinearToPredRow {
                name: "coefficients_longer_than_keys",
                lean: "LinearSyntax.linearTerm の (_, _) => .integer 0 の腕、LinearizationExamples.lean の (Linear.mk [1,9] 2).toPred [.var 0]",
                keys: vec![var(0)],
                line: linear_form(vec![1, 9], 2),
                expected: le(add(scale(1, var(0)), int(0)), int(2)),
            },
            LinearToPredRow {
                name: "keys_longer_than_coefficients",
                lean: "LinearSyntax.linearTerm の (_, _) => .integer 0 の腕、LinearizationExamples.lean の (Linear.mk [1] 2).toPred [.var 0,.var 1]",
                keys: vec![var(0), var(1)],
                line: linear_form(vec![1], 2),
                expected: le(add(scale(1, var(0)), int(0)), int(2)),
            },
            LinearToPredRow {
                name: "empty_columns",
                lean: "LinearSyntax.linearTerm の (_, _) => .integer 0 の腕、LinearSyntax.Linear.toPred の le の腕",
                keys: Vec::new(),
                line: linear_form(Vec::new(), -5),
                expected: le(int(0), int(-5)),
            },
            LinearToPredRow {
                name: "composite_key_is_preserved",
                lean: "LinearSyntax.linearTerm の (k::ks, c::cs) の腕、Linearization.lean の linearize が鍵にする data の値",
                keys: vec![box_five.clone()],
                line: linear_form(vec![2], 7),
                expected: le(add(scale(2, box_five), int(0)), int(7)),
            },
        ];
        for row in &linear_rows {
            let table = key_table(row.keys.clone());
            let (result, usage, _) = run_linear_to_pred(u64::MAX, &table, &row.line);
            assert_eq!(usage.reserved, 0, "{}: 終わりの予約数", row.name);
            assert!(usage.used > 0, "{}: 仕事を数える", row.name);
            assert_eq!(
                result,
                Ok(row.expected.clone()),
                "{}（Lean: {}）",
                row.name,
                row.lean
            );
        }

        let nnf_rows = vec![
            NnfToPredRow {
                name: "truth",
                lean: "CertificateSyntax.NNF.toPred の .truth の腕",
                keys: Vec::new(),
                nodes: vec![NnfNode::Truth],
                root: NnfIx(0),
                expected: Pred::True,
            },
            NnfToPredRow {
                name: "falsity",
                lean: "CertificateSyntax.NNF.toPred の .falsity の腕",
                keys: Vec::new(),
                nodes: vec![NnfNode::Falsity],
                root: NnfIx(0),
                expected: Pred::False,
            },
            NnfToPredRow {
                name: "literal_positive",
                lean: "CertificateSyntax.NNF.toPred の .literal の腕（negative = false）",
                keys: Vec::new(),
                nodes: vec![NnfNode::Literal {
                    atom: constructor_atom(),
                    negative: false,
                }],
                root: NnfIx(0),
                expected: constructor_atom(),
            },
            NnfToPredRow {
                name: "literal_negative",
                lean: "CertificateSyntax.NNF.toPred の .literal の腕（negative = true）",
                keys: Vec::new(),
                nodes: vec![NnfNode::Literal {
                    atom: membership_atom(),
                    negative: true,
                }],
                root: NnfIx(0),
                expected: negate(membership_atom()),
            },
            NnfToPredRow {
                name: "linear_zero_coefficient_kept",
                lean: "CertificateSyntax.NNF.toPred の .linear の腕、LinearizationExamples.lean の (Linear.mk [3,-1,0] 7).toPred [.var 0,.var 1,.var 0]",
                keys: vec![var(0), var(1), var(0)],
                nodes: vec![NnfNode::Linear(linear_form(vec![3, -1, 0], 7))],
                root: NnfIx(0),
                expected: le(
                    add(
                        scale(3, var(0)),
                        add(scale(-1, var(1)), add(scale(0, var(0)), int(0))),
                    ),
                    int(7),
                ),
            },
            NnfToPredRow {
                name: "and_of_linears",
                lean: "CertificateSyntax.NNF.toPred の .and の腕、LogicNormalizationExamples.lean の cases28 の (.eq (.var 0) (.integer 2), false) の出力",
                keys: vec![var(0)],
                nodes: vec![
                    NnfNode::Linear(linear_form(vec![1], 2)),
                    NnfNode::Linear(linear_form(vec![-1], -2)),
                    NnfNode::And(NnfIx(0), NnfIx(1)),
                ],
                root: NnfIx(2),
                expected: conj(
                    le(add(scale(1, var(0)), int(0)), int(2)),
                    le(add(scale(-1, var(0)), int(0)), int(-2)),
                ),
            },
            NnfToPredRow {
                name: "or_of_linears",
                lean: "CertificateSyntax.NNF.toPred の .or の腕、LogicNormalizationExamples.lean の cases28 の (.or belowOne differentThree, false) の出力",
                keys: vec![var(0)],
                nodes: vec![
                    NnfNode::Linear(linear_form(vec![1], 0)),
                    NnfNode::Linear(linear_form(vec![1], 2)),
                    NnfNode::Linear(linear_form(vec![-1], -4)),
                    NnfNode::Or(NnfIx(1), NnfIx(2)),
                    NnfNode::Or(NnfIx(0), NnfIx(3)),
                ],
                root: NnfIx(4),
                expected: disj(
                    le(add(scale(1, var(0)), int(0)), int(0)),
                    disj(
                        le(add(scale(1, var(0)), int(0)), int(2)),
                        le(add(scale(-1, var(0)), int(0)), int(-4)),
                    ),
                ),
            },
            NnfToPredRow {
                name: "and_inside_or",
                lean: "CertificateSyntax.NNF.toPred の .and・.or の腕、LogicNormalizationExamples.lean の cases28 の (.and belowOne differentThree, true) の出力",
                keys: vec![var(0)],
                nodes: vec![
                    NnfNode::Linear(linear_form(vec![-1], -1)),
                    NnfNode::Linear(linear_form(vec![1], 3)),
                    NnfNode::Linear(linear_form(vec![-1], -3)),
                    NnfNode::And(NnfIx(1), NnfIx(2)),
                    NnfNode::Or(NnfIx(0), NnfIx(3)),
                ],
                root: NnfIx(4),
                expected: disj(
                    le(add(scale(-1, var(0)), int(0)), int(-1)),
                    conj(
                        le(add(scale(1, var(0)), int(0)), int(3)),
                        le(add(scale(-1, var(0)), int(0)), int(-3)),
                    ),
                ),
            },
        ];
        for row in &nnf_rows {
            let table = key_table(row.keys.clone());
            let arena = nnf_arena(row.nodes.clone());
            let (result, usage, _) = run_nnf_to_pred(u64::MAX, &table, &arena, row.root);
            assert_eq!(usage.reserved, 0, "{}: 終わりの予約数", row.name);
            assert!(usage.used > 0, "{}: 仕事を数える", row.name);
            assert_eq!(
                result,
                Ok(row.expected.clone()),
                "{}（Lean: {}）",
                row.name,
                row.lean
            );
        }
    }

    /// `normalize` の出力を述語へ写し、Lean の `cases28` が定める述語の形になることを
    /// 確かめる。
    ///
    /// 比べる入口は `normalize` と `NNF.toPred` の定義であり、証明書の検査器は通さない。
    /// 正規化の表が定める線形式を、右へ入れ子にした `add` と `scale`、末尾の
    /// `integer 0` を持つ述語の形まで写すことを確かめる。
    #[test]
    fn normalize_then_to_pred_matches_lean_shape() {
        let keys = key_table(vec![var(0)]);
        let below = below_one_atom();
        let different = different_three_atom();

        let rows: Vec<(&str, Pred, bool, Pred, &str)> = vec![
            (
                "eq_positive",
                Pred::Eq(var(0), int(2)),
                false,
                conj(
                    le(add(scale(1, var(0)), int(0)), int(2)),
                    le(add(scale(-1, var(0)), int(0)), int(-2)),
                ),
                "LogicNormalizationExamples.lean の cases28 の (.eq (.var 0) (.integer 2), false) と CertificateSyntax.NNF.toPred の .and の腕",
            ),
            (
                "le_negative",
                Pred::Le(var(0), int(2)),
                true,
                le(add(scale(-1, var(0)), int(0)), int(-3)),
                "LogicNormalizationExamples.lean の cases28 の (.le (.var 0) (.integer 2), true) と CertificateSyntax.NNF.toPred の .linear の腕",
            ),
            (
                "not_member",
                negate(membership_atom()),
                false,
                negate(membership_atom()),
                "LogicNormalizationExamples.lean の cases28 の (.not membership, false) と CertificateSyntax.NNF.toPred の .literal の腕",
            ),
            (
                "or_positive",
                disj(below.clone(), different.clone()),
                false,
                disj(
                    le(add(scale(1, var(0)), int(0)), int(0)),
                    disj(
                        le(add(scale(1, var(0)), int(0)), int(2)),
                        le(add(scale(-1, var(0)), int(0)), int(-4)),
                    ),
                ),
                "LogicNormalizationExamples.lean の cases28 の (.or belowOne differentThree, false) と CertificateSyntax.NNF.toPred の .or の腕",
            ),
            (
                "not_and_de_morgan",
                negate(conj(below, different)),
                false,
                disj(
                    le(add(scale(-1, var(0)), int(0)), int(-1)),
                    conj(
                        le(add(scale(1, var(0)), int(0)), int(3)),
                        le(add(scale(-1, var(0)), int(0)), int(-3)),
                    ),
                ),
                "LogicNormalizationExamples.lean の 62〜64 行目の Not(And(belowOne, differentThree)) と CertificateSyntax.NNF.toPred の .and・.or の腕",
            ),
        ];
        for (name, pred, negative, expected, lean) in &rows {
            let (converted, usage) = normalize_then_to_pred(&keys, pred, *negative);
            assert_eq!(usage.reserved, 0, "{name}: 写しの予約数");
            assert!(usage.used > 0, "{name}: 写しの仕事を数える");
            assert_eq!(converted, Ok(expected.clone()), "{name}（Lean: {lean}）");
        }
    }

    /// 正規化と述語への写しが閉じた評価を保つことを、Lean の `Pred.evalClosed` の
    /// 入口で一件ずつ比べる。各行の Lean の宣言名と、比べる入口を文字列に置く。
    ///
    /// 正の行は `LogicNormalizationExamples.cases28` の対応する行（と
    /// `CertificateSyntax.NNF.toPred` の腕）を、負の行は同じ述語の `Not` を表す。
    /// 証明書の検査器（`Certificate.check`・`CertificateKernel.check`）は通さず、
    /// `Pred.evalClosed` の三値の結果だけを比べる。Eq・Le・Lt の行は、鍵の表を
    /// 空にしても整数の線形式へ正規化できる。
    #[test]
    fn normalize_preserves_closed_evaluation() {
        let keys = key_table(Vec::new());
        let nan = Term::Float64(0x7ff8_0000_0000_0000);
        let target = Term::TargetValue(scope::Target::Path(scope::Path::parse("/a").unwrap()));
        let other_target =
            Term::TargetValue(scope::Target::Path(scope::Path::parse("/b").unwrap()));
        let rows: Vec<(&str, Pred, bool, Option<bool>, &str)> = vec![
            (
                "truth",
                Pred::True,
                false,
                Some(true),
                "LogicNormalizationExamples.cases28 の (.truth, false) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "truth_negated",
                Pred::True,
                true,
                Some(false),
                "LogicNormalizationExamples.cases28 の (.truth, true) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "falsity",
                Pred::False,
                false,
                Some(false),
                "LogicNormalizationExamples.cases28 の (.falsity, false) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "falsity_negated",
                Pred::False,
                true,
                Some(true),
                "LogicNormalizationExamples.cases28 の (.falsity, true) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "eq_true",
                Pred::Eq(int(3), int(3)),
                false,
                Some(true),
                "LogicNormalizationExamples.cases28 の (.eq ...) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "eq_true_negated",
                Pred::Eq(int(3), int(3)),
                true,
                Some(false),
                "LogicNormalizationExamples.cases28 の (.eq ..., true) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "eq_false",
                Pred::Eq(int(3), int(4)),
                false,
                Some(false),
                "LogicNormalizationExamples.cases28 の (.eq ...) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "eq_false_negated",
                Pred::Eq(int(3), int(4)),
                true,
                Some(true),
                "LogicNormalizationExamples.cases28 の (.eq ..., true) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "le_true",
                Pred::Le(int(3), int(3)),
                false,
                Some(true),
                "LogicNormalizationExamples.cases28 の (.le ...) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "le_false",
                Pred::Le(int(4), int(3)),
                false,
                Some(false),
                "LogicNormalizationExamples.cases28 の (.le ...) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "lt_true",
                Pred::Lt(int(2), int(3)),
                false,
                Some(true),
                "LogicNormalizationExamples.cases28 の (.lt ...) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "lt_false",
                Pred::Lt(int(3), int(3)),
                false,
                Some(false),
                "LogicNormalizationExamples.cases28 の (.lt ...) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "compare_nan",
                Pred::Compare {
                    sort: Sort::Float64,
                    op: Comparison::Eq,
                    left: nan.clone(),
                    right: nan.clone(),
                },
                false,
                Some(false),
                "ClosedEvaluation.Pred.evalClosed の .compare（Observation.compare と ieeeCompare）",
            ),
            (
                "compare_nan_negated",
                Pred::Compare {
                    sort: Sort::Float64,
                    op: Comparison::Eq,
                    left: nan.clone(),
                    right: nan.clone(),
                },
                true,
                Some(true),
                "ClosedEvaluation.Pred.evalClosed の .compare の否定（ieeeCompare）",
            ),
            (
                "float_class_nan",
                Pred::FloatClass {
                    width: FloatWidth::Binary64,
                    class: FloatClass::Nan,
                    value: nan,
                },
                false,
                Some(true),
                "ClosedEvaluation.Pred.evalClosed の .floatClass（ieeeClass 52 11）",
            ),
            (
                "decimal_represented",
                Pred::DecimalRepresented(Term::Decimal {
                    coefficient: 1,
                    scale: 0,
                }),
                false,
                Some(true),
                "ClosedEvaluation.Pred.evalClosed の .decimalRepresented",
            ),
            (
                "decimal_unrepresented",
                Pred::DecimalRepresented(Term::Decimal {
                    coefficient: 1,
                    scale: 29,
                }),
                false,
                Some(false),
                "ClosedEvaluation.Pred.evalClosed の .decimalRepresented（scale の上限）",
            ),
            (
                "characters_in",
                Pred::CharactersIn {
                    text: text("abc"),
                    lo: 'a',
                    hi: 'z',
                },
                false,
                Some(true),
                "ClosedEvaluation.Pred.evalClosed の .charactersIn",
            ),
            (
                "characters_out",
                Pred::CharactersIn {
                    text: text("abz"),
                    lo: 'a',
                    hi: 'y',
                },
                false,
                Some(false),
                "ClosedEvaluation.Pred.evalClosed の .charactersIn",
            ),
            (
                "member_target",
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: target,
                    range: scope::Range::Path(scope::PathPattern::parse("/a").unwrap()),
                },
                false,
                Some(true),
                "ClosedEvaluation.Pred.evalClosed の .member（SnapshotMem none）",
            ),
            (
                "member_target_not",
                Pred::Member {
                    kind: scope::Kind::Path,
                    value: other_target,
                    range: scope::Range::Path(scope::PathPattern::parse("/a").unwrap()),
                },
                false,
                Some(false),
                "ClosedEvaluation.Pred.evalClosed の .member（SnapshotMem none）",
            ),
            (
                "constructor_is",
                Pred::ConstructorIs {
                    value: data("C", Vec::new()),
                    constructor: ConName::from_text("C"),
                },
                false,
                Some(true),
                "ClosedEvaluation.Pred.evalClosed の .constructorIs",
            ),
            (
                "and_true",
                conj(Pred::Eq(int(1), int(1)), Pred::Le(int(1), int(2))),
                false,
                Some(true),
                "LogicNormalizationExamples.cases28 の (.and ...) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "and_true_negated",
                conj(Pred::Eq(int(1), int(1)), Pred::Le(int(1), int(2))),
                true,
                Some(false),
                "LogicNormalizationExamples.cases28 の (.and ..., true) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "or_false",
                disj(Pred::Eq(int(1), int(2)), Pred::Lt(int(2), int(2))),
                false,
                Some(false),
                "LogicNormalizationExamples.cases28 の (.or ...) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "or_false_negated",
                disj(Pred::Eq(int(1), int(2)), Pred::Lt(int(2), int(2))),
                true,
                Some(true),
                "LogicNormalizationExamples.cases28 の (.or ..., true) と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "not_not",
                negate(negate(Pred::Eq(int(1), int(1)))),
                false,
                Some(true),
                "LogicNormalizationExamples.cases28 の Not の二重反転と ClosedEvaluation.Pred.evalClosed",
            ),
            (
                "not_not_negated",
                negate(negate(Pred::Eq(int(1), int(1)))),
                true,
                Some(false),
                "LogicNormalizationExamples.cases28 の Not の二重反転と ClosedEvaluation.Pred.evalClosed",
            ),
        ];
        for (name, pred, negative, expected, lean) in rows {
            let original = if negative {
                run_closed_eval(&negate(pred.clone()))
            } else {
                run_closed_eval(&pred)
            };
            assert_eq!(
                original, expected,
                "row {name}（Lean: {lean}）: 元の閉じた評価"
            );
            let (converted, usage) = normalize_then_to_pred(&keys, &pred, negative);
            assert_eq!(usage.reserved, 0, "row {name}: 写しの予約数");
            assert!(usage.used > 0, "row {name}: 写しの仕事を数える");
            let converted = match converted {
                Ok(converted) => converted,
                Err(stop) => panic!("row {name}（Lean: {lean}）: 写しが止まった {stop:?}"),
            };
            assert_eq!(
                run_closed_eval(&converted),
                expected,
                "row {name}（Lean: {lean}）: 正規化した述語の閉じた評価"
            );
        }
    }

    /// 述語への写しが、節を作る直前に仕事を数え、上限が尽きたときは成功した操作の
    /// 接頭辞で止まることを確かめる。
    ///
    /// 十分な上限の記録を取り、上限を 0 から成功に要する数まで一つずつ増やした実行の
    /// 記録が、その接頭辞と一致することを確かめる。使用数と上限の単純な等号だけを
    /// 条件にしない（計上を操作の後にしても等号は成り立つ）。
    #[test]
    fn to_pred_counts_work_before_building() {
        let keys = key_table(vec![var(0), var(1)]);
        let line = linear_form(vec![1, 0], 3);
        let (full_result, full_usage, full_log) = run_linear_to_pred(u64::MAX, &keys, &line);
        assert!(matches!(&full_result, Ok(Pred::Le(..))), "十分な上限の結果");
        assert_eq!(full_usage.reserved, 0, "十分な上限の予約");
        let full_used = u64::try_from(full_log.len()).unwrap();
        assert_eq!(full_used, full_usage.used, "記録の長さは成功した操作の数");
        // 深い `integer 0`、各対の読み・鍵の複製（訪問と生成）・`scale`・`add`、
        // 上端の `integer`、`le` の順に数える。
        assert_eq!(
            full_used,
            5 * u64::try_from(line.coefficients.len()).unwrap() + 3,
            "線形の写しの仕事の数"
        );
        for limit in 0..full_used {
            let (result, usage, log) = run_linear_to_pred(limit, &keys, &line);
            assert_eq!(
                result,
                Err(ProofStop::StepsExhausted),
                "線形の上限 {limit}: 止まる"
            );
            assert_eq!(usage.used, limit, "線形の上限 {limit}: 成功した操作の数");
            assert_eq!(usage.reserved, 0, "線形の上限 {limit}: 予約は無い");
            let prefix = usize::try_from(limit).unwrap();
            assert_eq!(
                log.as_slice(),
                &full_log[..prefix],
                "線形の上限 {limit}: 成功した操作の接頭辞"
            );
        }
        let (result, usage, log) = run_linear_to_pred(full_used, &keys, &line);
        assert_eq!(result, full_result, "ちょうどの上限で成功する");
        assert_eq!(usage.used, full_usage.used, "ちょうどの上限の使用数");
        assert_eq!(log, full_log, "ちょうどの上限の操作の記録");

        // NNF の写しも、二つの子を持つ節で同じ性質を持つ。
        let arena = nnf_arena(vec![
            NnfNode::Linear(linear_form(vec![1], 2)),
            NnfNode::Literal {
                atom: membership_atom(),
                negative: true,
            },
            NnfNode::And(NnfIx(0), NnfIx(1)),
        ]);
        let root = NnfIx(2);
        let (full_result, full_usage, full_log) = run_nnf_to_pred(u64::MAX, &keys, &arena, root);
        assert!(
            matches!(&full_result, Ok(Pred::And(..))),
            "十分な上限の結果"
        );
        assert_eq!(full_usage.reserved, 0, "十分な上限の予約");
        let full_used = u64::try_from(full_log.len()).unwrap();
        assert_eq!(full_used, full_usage.used, "記録の長さは成功した操作の数");
        // 根の節 1、線形の子（訪問 1 と `linear_to_pred` の 8）、原子の子（訪問 1・
        // `clone_pred` の 4・`Not` の 1）、`And` の節 1 の順に数える。
        assert_eq!(full_used, 17, "NNF の写しの仕事の数");
        for limit in 0..full_used {
            let (result, usage, log) = run_nnf_to_pred(limit, &keys, &arena, root);
            assert_eq!(
                result,
                Err(ProofStop::StepsExhausted),
                "NNF の上限 {limit}: 止まる"
            );
            assert_eq!(usage.used, limit, "NNF の上限 {limit}: 成功した操作の数");
            assert_eq!(usage.reserved, 0, "NNF の上限 {limit}: 予約は無い");
            let prefix = usize::try_from(limit).unwrap();
            assert_eq!(
                log.as_slice(),
                &full_log[..prefix],
                "NNF の上限 {limit}: 成功した操作の接頭辞"
            );
        }
        let (result, usage, log) = run_nnf_to_pred(full_used, &keys, &arena, root);
        assert_eq!(result, full_result, "ちょうどの上限で成功する");
        assert_eq!(usage.used, full_usage.used, "ちょうどの上限の使用数");
        assert_eq!(log, full_log, "ちょうどの上限の操作の記録");
    }

    /// 長い線形式の鍵の数。gc-stress では小さくする（07-03「Long-running targets and policy
    /// self-tests」）。
    fn wide_linear_key_count() -> u32 {
        if cfg!(feature = "gc-stress") {
            10_000
        } else {
            1_000_000
        }
    }

    /// 1,000,000 個（gc-stress では 10,000 個）の鍵を持つ線形式を、Rust のスタックを
    /// 積まずに述語へ写すことを確かめる。
    ///
    /// 係数は偶数番目を 1、奇数番目を 0 にし、係数 0 の `scale` を省かないことを
    /// 確かめる。結果の `add` の右の鎖を明示の積み重ねで辿り、対の係数と鍵の番号が
    /// 元の順に並ぶこと、最も深い節が `integer 0` であることを確かめる。上限は
    /// `u64::MAX` にし、使用数が入力の鍵の数以上であることを確かめる（入口で止まった
    /// 実行を成功としない）。
    #[test]
    #[ignore = "long: 1,000,000 鍵の線形式の述語への符号化"]
    fn wide_linear_fact_is_encoded_without_recursion() {
        let count = wide_linear_key_count();
        let count_u64 = u64::from(count);
        let capacity = usize::try_from(count).unwrap();
        let mut keys = Vec::with_capacity(capacity);
        let mut coefficients = Vec::with_capacity(capacity);
        for index in 0..count {
            keys.push(var(index));
            coefficients.push(if index % 2 == 0 { 1 } else { 0 });
        }
        let line = linear_form(coefficients, 42);
        let table = key_table(keys);
        let (result, usage, _) = run_linear_to_pred(u64::MAX, &table, &line);
        assert_eq!(usage.reserved, 0, "終わりの予約数");
        assert!(
            usage.used >= count_u64,
            "使用数 {} が鍵の数 {} より少ない",
            usage.used,
            count
        );
        let pred = match result {
            Ok(pred) => pred,
            Err(stop) => panic!("広い線形式の写しで止まった: {stop:?}"),
        };
        let Pred::Le(left, right) = &pred else {
            panic!("線形式の写しが le でない");
        };
        assert_eq!(*right, int(42), "上端");
        let mut index: u32 = 0;
        let mut current: &Term = left;
        while let Term::Add(prefix, rest) = current {
            let Term::Scale(coefficient, key) = prefix.as_ref() else {
                panic!("add の左が scale でない");
            };
            let want = if index.is_multiple_of(2) { 1 } else { 0 };
            assert_eq!(*coefficient, want, "鍵 {index} の係数");
            assert!(
                matches!(key.as_ref(), Term::Var(TermVar::Bound(bound)) if *bound == index),
                "鍵 {index} が元の項でない"
            );
            index += 1;
            current = rest.as_ref();
        }
        assert_eq!(current, &int(0), "右の鎖の最も深い節");
        assert_eq!(index, count, "鍵の数だけ add を辿る");
    }
}
