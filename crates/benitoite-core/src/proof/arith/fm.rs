//! Fourier–Motzkin の消去（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! 鍵を一つずつ消す。残った式を、消す鍵の係数の符号で正・負・零に分ける。正と負の
//! 組ごとに、相手の係数の絶対値を乗数にして `combine` した式を作る。`a·x + p ≤ b`
//! と `c·x + q ≤ d`（`a > 0`、`c < 0`）から `(−c)·前 + a·後` を作ると x の係数が
//! `−c·a + a·c = 0` になる。`−c` と `a` はどちらも正の整数であり、最大公約数で
//! 割っても x の係数は 0 のままである。割った乗数も正の整数であり、Lean の
//! `linearCombination` は非負の任意の乗数を受理する。乗数を割るのは、保存幅を
//! 必要以上に早く超えないためである。
//!
//! 全ての係数が 0 で上端が負の式が得られたら、その式を作った組の連鎖だけを
//! `Derive` の節に書き、最後の式の位置を `CloseLinear` で読む。使わなかった組は
//! 証明書に書かない。
//!
//! 矛盾が無ければ鍵の値を有理数で選べるので閉じない。閉じないときは消去の段の
//! 記録を呼ぶ側へ返し、整数の判断がその記録から後ろ向きの代入で解を選ぶ
//! （`integer`・`rational`）。同じ消去を二度行わない。
//!
//! 丸めは、まず丸めずに消去し、閉じなかったときと、係数の表現外で止まったときに
//! 試す。丸めで係数が小さくなる問い合わせを表現外として捨てないためである。丸めた
//! 式は必ず証明書の `Round` の節として書いてから使い、節を書かずに使わない。
//! 丸めは入力の事実だけに働き、消去で作った式は丸めない。`2·x ≤ 1 ∧ 1 ≤ 2·x` は
//! 有理数の解だけを持つが、二つの事実をそれぞれ `x ≤ 0` と `−x ≤ −1` に丸めると
//! `0 ≤ −1` を導いて閉じる。整数の分枝は `integer` が行う。
//!
//! 正と負のどちらか一方しか無い鍵は、値をその側へ十分に大きく（正だけなら小さく、
//! 負だけなら大きく）取れば残りの式を満たすので、その鍵を持つ式を落として先へ進む。
//! どの事実にも非零の係数を持たない鍵は、消去の対象から外す。重複した鍵の列は
//! ここで落ちる。係数が 0 の式はそのまま次の段へ運ぶ。係数の積と和は保存幅 `i128`
//! で求め、収まらなければ `ProofStop::CoefficientRepresentation` で止める
//! （飽和させない）。
//!
//! 組み立ての段が最終の鍵の表へ写せるよう、導出の期待する式はこの枝の鍵の位置で
//! 持つ（区間・差分の経路と同じ中間の形。設計書 01-12「Core calculus formalization with refinements」）。
//!
//! 組を一つ作るごとに `Operation::Node` を二回（二つの式を読む）と
//! `Operation::Element` を一回（新しい式の枠）、係数を一つ作るごとに
//! `Operation::Element` を一回、係数の積と和を `proof::coefficient` の一演算として
//! 数える。乗数の最大公約数と割り算も一操作ずつ数える。捨てる組も、作った数の分
//! だけ数える。組の数が上限に届いたら、計上器が `StepsExhausted` を返して止まる。

use std::collections::HashMap;

use super::super::certificate::{CertificateTree, Linear, LinearStep, RefIx, RefutationNode};
use super::super::coefficient::{Binary, CoefficientFailure, binary, neg};
use super::super::keys::KeyTable;
use super::super::outcome::ProofMeasures;
use super::super::steps::{ActionSink, Operation, Phase, ProofStop, StepMeter};
use super::integer;

/// 消去の段。探索の葉の算術として数える。
const PHASE: Phase = Phase::Search;

/// 消去の途中の式。係数は鍵の表の位置の並びで、消した鍵の位置は 0 になる。
struct Row {
    /// 鍵の表の順の係数。幅はこの枝の鍵の数である。
    coefficients: Vec<i128>,
    /// 上端。
    bound: i128,
    /// この式を作った組。事実そのものなら `None`。
    origin: Option<Origin>,
    /// 事実そのもののとき、証明書の枝での事実の位置。
    fact: Option<u32>,
}

/// この式を導いた導出。事実そのものなら `None`。
enum Origin {
    /// 二つの式の結合。子の番号は `rows` の位置である。
    Combine {
        /// 正の係数を持つ式の位置。
        positive: u32,
        /// 負の係数を持つ式の位置。
        negative: u32,
        /// 正の係数を持つ式の乗数（相手の負の係数の絶対数を最大公約数で割った値）。
        positive_multiplier: i128,
        /// 負の係数を持つ式の乗数（相手の正の係数を最大公約数で割った値）。
        negative_multiplier: i128,
    },
    /// 一つの事実を最大公約数で丸めた式。
    Round {
        /// 元の事実の位置（`rows` の位置）。
        source: u32,
        /// 正の除数（元の係数の最大公約数）。
        divisor: i128,
    },
}

/// 消去の段の記録。有理数の解の後ろ向きの代入が使う。
///
/// 消した鍵を後ろから選び直すには、鍵ごとの消す前の式の並びが要る。同じ消去を
/// 有理数の解の選択でもう一度行わないよう、消去した式と段の並びをそのまま返す。
pub(super) struct Elimination {
    /// 消去の途中の式。事実と `Combine`・`Round` で作った式を含む。
    rows: Vec<Row>,
    /// 鍵の位置ごとの、消す前の段の式の位置。消去対象にしなかった鍵は空である。
    stages: Vec<Vec<u32>>,
    /// 全ての鍵を消した後に残った式の位置。
    current: Vec<u32>,
    /// 消去した順。後ろ向きの代入はこの逆順に値を選ぶ。
    order: Vec<u32>,
    /// 改善した消去順と式の再利用を使ったか。後ろ向きの代入の数えを分ける。
    optimized: bool,
}

impl Elimination {
    /// 消去をせずに済んだとき（全ての上端が非負）の空の記録。
    fn empty() -> Self {
        Self {
            rows: Vec::new(),
            stages: Vec::new(),
            current: Vec::new(),
            order: Vec::new(),
            optimized: false,
        }
    }

    /// 消去で作った式と段の並びから記録を作る。
    fn from_rows(rows: Vec<Row>, eliminated: Eliminated) -> Self {
        Self {
            rows,
            stages: eliminated.stages,
            current: eliminated.current,
            order: eliminated.order,
            optimized: eliminated.optimized,
        }
    }

    /// 消去した順。後ろ向きの代入が読む。
    pub(super) fn order(&self) -> &[u32] {
        &self.order
    }

    /// 改善した消去順を使ったか。後ろ向きの代入が読む。
    pub(super) fn optimized(&self) -> bool {
        self.optimized
    }

    /// 段の並び。有理数の解の後ろ向きの代入が読む。
    pub(super) fn stages(&self) -> &[Vec<u32>] {
        &self.stages
    }

    /// 全ての鍵を消した後に残った式の位置。
    pub(super) fn current(&self) -> &[u32] {
        &self.current
    }

    /// 式を一つ引く。範囲外なら `None`。
    pub(super) fn row(&self, index: u32) -> Option<(&[i128], i128)> {
        let position = usize::try_from(index).ok()?;
        let row = self.rows.get(position)?;
        Some((&row.coefficients, row.bound))
    }
}

/// 消去の結果。矛盾が見つかったか、有理数の解の選択に使う記録を返すかである。
pub(super) enum FourierMotzkin {
    /// 矛盾を導いて枝を閉じた。
    Closed(RefIx),
    /// 矛盾が無く、有理数の解がある。記録から後ろ向きの代入で解を選ぶ。
    Feasible(Elimination),
}

/// 一つの消去の走査の結果。
enum EliminateOutcome {
    /// 全ての係数が零で上端が負の式を作った（`rows` の位置）。
    Contradiction(u32),
    /// 矛盾が無い。
    Feasible(Eliminated),
}

/// 矛盾が無かった消去の、段の並びと最後の式。
struct Eliminated {
    /// 鍵の位置ごとの、消す前の段の式の位置。
    stages: Vec<Vec<u32>>,
    /// 全ての鍵を消した後に残った式の位置。
    current: Vec<u32>,
    /// 消去した順。
    order: Vec<u32>,
    /// 改善した消去順と式の再利用を使ったか。
    optimized: bool,
}

/// 二つの式の結合の結果。
struct Combined {
    /// 結合した式の係数。
    coefficients: Vec<i128>,
    /// 結合した式の上端。
    bound: i128,
    /// 全ての係数が零か。捨てる組と矛盾の判定に使う。
    all_zero: bool,
}

/// 固定幅の演算の失敗を、証明の停止の理由へ写す。
///
/// 保存幅の外は `CoefficientRepresentation` とし、steps の超過と混ぜない。
/// 負号と加算に零除数は無いので、起きたなら内部の不具合である。
fn represented(result: Result<i128, CoefficientFailure>) -> Result<i128, ProofStop> {
    match result {
        Ok(value) => Ok(value),
        Err(CoefficientFailure::NotRepresented) => Err(ProofStop::CoefficientRepresentation),
        Err(CoefficientFailure::ZeroDivisor) => Err(ProofStop::Malformed),
    }
}

/// Fourier–Motzkin の消去で枝を閉じる。閉じないときは消去の記録を返す。
///
/// `facts` の位置は証明書の事実の番号であり、`next_fact` は導出した式を足す最初の
/// 位置である。閉じたときは `Derive` と `CloseLinear` の節を足し、その根を返す。
/// 閉じないときは、有理数の解の選択に使う消去の記録を返す。
pub(super) fn close_fourier_motzkin<S: ActionSink>(
    keys: &KeyTable,
    facts: &[(u32, Linear)],
    next_fact: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
    optimized: bool,
) -> Result<FourierMotzkin, ProofStop> {
    let width = keys.len();
    let Ok(width_usize) = usize::try_from(width) else {
        return Err(ProofStop::Malformed);
    };

    // 全ての事実の上端が非負なら、全ての鍵を 0 にした割当が全ての事実を満たす
    // （0 ≤ 上端）。これは有理数（と整数）の解なので、消去をせずに閉じないと返す。
    // 解を一つ見つけただけであり、閉じたとは言わない。
    let mut zero_is_model = true;
    for (_, linear) in facts {
        meter.work(PHASE, Operation::Node)?;
        meter.work(PHASE, Operation::CompareWord)?;
        if linear.bound < 0 {
            zero_is_model = false;
            break;
        }
    }
    if zero_is_model {
        return Ok(FourierMotzkin::Feasible(Elimination::empty()));
    }

    // 事実を式に写す。係数の列は事実を作ったときの鍵の数より短いことがあるので、
    // 足りない位置は 0 として読む（差分の経路と同じ扱い。鍵の位置は先頭から
    // 増えるので、短い列は今の幅の接頭辞である）。幅より後ろに非零の係数が
    // あれば、鍵の表と式の形が食い違っているので止める。
    let mut rows: Vec<Row> = Vec::new();
    let mut current: Vec<u32> = Vec::new();
    for (position, linear) in facts {
        meter.work(PHASE, Operation::Node)?;
        let mut coefficients: Vec<i128> = Vec::new();
        let mut all_zero = true;
        let mut index: usize = 0;
        while index < width_usize {
            meter.work(PHASE, Operation::Element)?;
            let coefficient = linear.coefficients.get(index).copied().unwrap_or(0);
            meter.work(PHASE, Operation::CompareWord)?;
            if coefficient != 0 {
                all_zero = false;
            }
            coefficients.push(coefficient);
            index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
        }
        while let Some(coefficient) = linear.coefficients.get(index) {
            meter.work(PHASE, Operation::CompareWord)?;
            if *coefficient != 0 {
                return Err(ProofStop::Malformed);
            }
            index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
        }
        meter.work(PHASE, Operation::Element)?;
        let row = u32::try_from(rows.len()).map_err(|_| ProofStop::Malformed)?;
        rows.push(Row {
            coefficients,
            bound: linear.bound,
            origin: None,
            fact: Some(*position),
        });
        if all_zero {
            // 零係数で上端が非負の式は恒真なので先へ運ばない。負ならその時点で
            // 矛盾である（定数の矛盾は探索が先に読むが、算術の入口でも閉じる）。
            meter.work(PHASE, Operation::CompareWord)?;
            if linear.bound < 0 {
                return close_with_row(row, &rows, next_fact, tree, meter, measures)
                    .map(FourierMotzkin::Closed);
            }
            continue;
        }
        meter.work(PHASE, Operation::Element)?;
        current.push(row);
    }

    // どの式にも非零の係数を持たない鍵は、消去の対象から外す。重複した鍵の列は
    // ここで落ちる。
    let active = active_keys(width, &rows, &current, meter)?;

    // まず丸めずに消去する。丸めは表現外の停止より後に試すので、保存幅を超える
    // 結合はここで `CoefficientRepresentation` として止まる。ただし、その停止を
    // そのまま返さず、丸めで係数が小さくなるなら丸めた消去を試す（下）。
    let unrounded = match eliminate(width, &mut rows, &current, &active, meter, optimized) {
        Ok(EliminateOutcome::Contradiction(contradiction)) => {
            return close_with_row(contradiction, &rows, next_fact, tree, meter, measures)
                .map(FourierMotzkin::Closed);
        }
        Ok(EliminateOutcome::Feasible(eliminated)) => Some(eliminated),
        Err(ProofStop::CoefficientRepresentation) => None,
        Err(stop) => return Err(stop),
    };

    // 有理数の解だけを持つ系を、係数の最大公約数による丸めで引き締める。丸めた式は
    // `Round` の導出として記録し、その式だけを使ってもう一度消去する。丸めた式を
    // 証明書に書かずに使うことはしない。最大公約数が 1 の式は元のまま使う。
    let mut tightened: Vec<u32> = Vec::new();
    let mut rounded_any = false;
    for row_index in &current {
        let position = usize::try_from(*row_index).map_err(|_| ProofStop::Malformed)?;
        let row = rows.get(position).ok_or(ProofStop::Malformed)?;
        match integer::round_linear(&row.coefficients, row.bound, PHASE, meter)? {
            None => {
                meter.work(PHASE, Operation::Element)?;
                tightened.push(*row_index);
            }
            Some(rounded) => {
                rounded_any = true;
                let source = *row_index;
                let row = u32::try_from(rows.len()).map_err(|_| ProofStop::Malformed)?;
                meter.work(PHASE, Operation::Element)?;
                rows.push(Row {
                    coefficients: rounded.coefficients,
                    bound: rounded.bound,
                    origin: Some(Origin::Round {
                        source,
                        divisor: rounded.divisor,
                    }),
                    fact: None,
                });
                meter.work(PHASE, Operation::Element)?;
                tightened.push(row);
            }
        }
    }
    if !rounded_any {
        return match unrounded {
            Some(eliminated) => Ok(FourierMotzkin::Feasible(Elimination::from_rows(
                rows, eliminated,
            ))),
            None => Err(ProofStop::CoefficientRepresentation),
        };
    }
    match eliminate(width, &mut rows, &tightened, &active, meter, optimized) {
        Ok(EliminateOutcome::Contradiction(contradiction)) => {
            close_with_row(contradiction, &rows, next_fact, tree, meter, measures)
                .map(FourierMotzkin::Closed)
        }
        Ok(EliminateOutcome::Feasible(eliminated)) => Ok(FourierMotzkin::Feasible(
            Elimination::from_rows(rows, eliminated),
        )),
        // 丸めた消去も保存幅に収まらないなら、丸めていない消去の記録があれば
        // 有理数の解を選べる。どちらも収まらないときだけ表現外とする。
        Err(ProofStop::CoefficientRepresentation) => match unrounded {
            Some(eliminated) => Ok(FourierMotzkin::Feasible(Elimination::from_rows(
                rows, eliminated,
            ))),
            None => Err(ProofStop::CoefficientRepresentation),
        },
        Err(stop) => Err(stop),
    }
}

/// どの式にも非零の係数を持たない鍵を除いた、消去する鍵の位置を返す。
///
/// 空の列を鍵ごとに分類し直さないための前処理である。位置は昇順に返す。
fn active_keys<S: ActionSink>(
    width: u32,
    rows: &[Row],
    initial: &[u32],
    meter: &mut StepMeter<'_, S>,
) -> Result<Vec<u32>, ProofStop> {
    let width_usize = usize::try_from(width).map_err(|_| ProofStop::Malformed)?;
    let mut active: Vec<bool> = Vec::new();
    for _ in 0..width_usize {
        meter.work(PHASE, Operation::Element)?;
        active.push(false);
    }
    for row_index in initial {
        let position = usize::try_from(*row_index).map_err(|_| ProofStop::Malformed)?;
        let row = rows.get(position).ok_or(ProofStop::Malformed)?;
        for (index, coefficient) in row.coefficients.iter().take(width_usize).enumerate() {
            meter.work(PHASE, Operation::CompareWord)?;
            if *coefficient != 0 {
                let Some(slot) = active.get_mut(index) else {
                    return Err(ProofStop::Malformed);
                };
                *slot = true;
            }
        }
    }
    let mut keys: Vec<u32> = Vec::new();
    for (index, nonzero) in active.iter().enumerate() {
        if *nonzero {
            meter.work(PHASE, Operation::Element)?;
            keys.push(u32::try_from(index).map_err(|_| ProofStop::Malformed)?);
        }
    }
    Ok(keys)
}

/// 式の並びから、`active` の鍵を先頭から一つずつ消し、矛盾の式を探す。
///
/// `initial` の式から始める。全ての係数が 0 で上端が負の式が見つかったら、その式の
/// `rows` の位置を返す。見つからなければ、後ろ向きの代入に使う段の並びを返す。
/// 結合で作った式は `rows` に足していく。丸めは呼ぶ側が `Round` の式を足してから
/// この関数を呼ぶ。
fn eliminate<S: ActionSink>(
    width: u32,
    rows: &mut Vec<Row>,
    initial: &[u32],
    active: &[u32],
    meter: &mut StepMeter<'_, S>,
    optimized: bool,
) -> Result<EliminateOutcome, ProofStop> {
    // 同じ係数と上端の式を二度作らない。結合の組が増えると同じ式が繰り返し
    // 作られ、段の式の並びが膨らむためである。写しの照合は式の要素ごとに
    // 数える。既にある式の位置を使っても、その式の導出は変わらない。
    // この改善と消去順の改善は、`dataEq` のある照会でのみ使う（設計書 02-05
    // 「Implication decision procedure」）。それ以外の照会は基準の順序と数えを保つ。
    let mut row_by_form: HashMap<(Vec<i128>, i128), u32> = HashMap::new();
    if optimized {
        for (position, row) in rows.iter().enumerate() {
            for _ in &row.coefficients {
                meter.work(PHASE, Operation::Element)?;
            }
            row_by_form
                .entry((row.coefficients.clone(), row.bound))
                .or_insert(u32::try_from(position).map_err(|_| ProofStop::Malformed)?);
        }
    }
    let mut current: Vec<u32> = Vec::new();
    for row_index in initial {
        meter.work(PHASE, Operation::Element)?;
        if !optimized {
            current.push(*row_index);
            continue;
        }
        let position = usize::try_from(*row_index).map_err(|_| ProofStop::Malformed)?;
        let row = rows.get(position).ok_or(ProofStop::Malformed)?;
        for _ in &row.coefficients {
            meter.work(PHASE, Operation::Element)?;
        }
        // 同じ形の式が既にあるなら、その位置を今の段へ入れる（重複は除く）。
        // 落とすと、その形の制約が段から抜けて完全性を損なうためである。
        let existing = row_by_form
            .get(&(row.coefficients.clone(), row.bound))
            .copied()
            .ok_or(ProofStop::Malformed)?;
        let mut present = false;
        for &candidate in &current {
            meter.work(PHASE, Operation::Node)?;
            if candidate == existing {
                present = true;
                break;
            }
        }
        if !present {
            current.push(existing);
        }
    }

    // 後ろ向きの代入が鍵の位置で段を引けるよう、消去しない鍵も含めて段を持つ。
    let width_usize = usize::try_from(width).map_err(|_| ProofStop::Malformed)?;
    let mut stages: Vec<Vec<u32>> = Vec::new();
    for _ in 0..width_usize {
        meter.work(PHASE, Operation::Element)?;
        stages.push(Vec::new());
    }

    // 消去の順を、初めの式の並びでの正と負の数の積が小さい鍵からにする。
    // 積の大きい鍵を先に消すと結合の組が増えて式の並びが膨らむためである。
    // 数える走査と候補の比較は、その仕事の直前に数える。改善を使わない照会は、
    // 基準どおり鍵の位置の順に消す。
    let mut order: Vec<u32> = Vec::new();
    if !optimized {
        order.extend_from_slice(active);
    }
    let mut counts: Vec<(u32, u64, u64)> = Vec::new();
    for &key in if optimized { active } else { &[] } {
        let key_index = usize::try_from(key).map_err(|_| ProofStop::Malformed)?;
        let mut positives_count: u64 = 0;
        let mut negatives_count: u64 = 0;
        for row_index in &current {
            meter.work(PHASE, Operation::Node)?;
            let position = usize::try_from(*row_index).map_err(|_| ProofStop::Malformed)?;
            let row = rows.get(position).ok_or(ProofStop::Malformed)?;
            meter.work(PHASE, Operation::CompareWord)?;
            let coefficient = *row
                .coefficients
                .get(key_index)
                .ok_or(ProofStop::Malformed)?;
            if coefficient > 0 {
                positives_count = positives_count.checked_add(1).ok_or(ProofStop::Malformed)?;
            } else if coefficient < 0 {
                negatives_count = negatives_count.checked_add(1).ok_or(ProofStop::Malformed)?;
            }
        }
        counts.push((key, positives_count, negatives_count));
    }
    while !counts.is_empty() {
        let mut best = 0usize;
        for index in 1..counts.len() {
            meter.work(PHASE, Operation::CompareWord)?;
            let (candidate_key, candidate_pos, candidate_neg) =
                counts.get(index).copied().ok_or(ProofStop::Malformed)?;
            let (best_key, best_pos, best_neg) =
                counts.get(best).copied().ok_or(ProofStop::Malformed)?;
            let candidate_rank = (
                candidate_pos.saturating_mul(candidate_neg),
                candidate_pos.saturating_add(candidate_neg),
                candidate_key,
            );
            let best_rank = (
                best_pos.saturating_mul(best_neg),
                best_pos.saturating_add(best_neg),
                best_key,
            );
            if candidate_rank < best_rank {
                best = index;
            }
        }
        order.push(counts.remove(best).0);
    }

    for key in &order {
        let key_index = usize::try_from(*key).map_err(|_| ProofStop::Malformed)?;
        let Some(stage) = stages.get_mut(key_index) else {
            return Err(ProofStop::Malformed);
        };
        for row_index in &current {
            meter.work(PHASE, Operation::Element)?;
            stage.push(*row_index);
        }

        let mut positives: Vec<u32> = Vec::new();
        let mut negatives: Vec<u32> = Vec::new();
        let mut zeros: Vec<u32> = Vec::new();
        for row_index in &current {
            meter.work(PHASE, Operation::Node)?;
            let position = usize::try_from(*row_index).map_err(|_| ProofStop::Malformed)?;
            let row = rows.get(position).ok_or(ProofStop::Malformed)?;
            meter.work(PHASE, Operation::CompareWord)?;
            let coefficient = *row
                .coefficients
                .get(key_index)
                .ok_or(ProofStop::Malformed)?;
            meter.work(PHASE, Operation::CompareWord)?;
            let destination = if coefficient > 0 {
                &mut positives
            } else if coefficient < 0 {
                &mut negatives
            } else {
                &mut zeros
            };
            meter.work(PHASE, Operation::Element)?;
            destination.push(*row_index);
        }

        if positives.is_empty() || negatives.is_empty() {
            // 片側しか無い鍵は、値をその側へ十分に取れば満たせる。その鍵を持つ式は
            // 落とし、係数が 0 の式だけを次の段へ運ぶ。
            current = zeros;
            continue;
        }

        let mut next: Vec<u32> = zeros;
        for positive in &positives {
            for negative in &negatives {
                // 組を一つ作る仕事。二つの式を読み、新しい式の枠を一つ作る。
                meter.work(PHASE, Operation::Node)?;
                meter.work(PHASE, Operation::Node)?;
                meter.work(PHASE, Operation::Element)?;
                let positive_position =
                    usize::try_from(*positive).map_err(|_| ProofStop::Malformed)?;
                let negative_position =
                    usize::try_from(*negative).map_err(|_| ProofStop::Malformed)?;
                let positive_row = rows.get(positive_position).ok_or(ProofStop::Malformed)?;
                let negative_row = rows.get(negative_position).ok_or(ProofStop::Malformed)?;
                let positive_coefficient = *positive_row
                    .coefficients
                    .get(key_index)
                    .ok_or(ProofStop::Malformed)?;
                let negative_coefficient = *negative_row
                    .coefficients
                    .get(key_index)
                    .ok_or(ProofStop::Malformed)?;
                // 乗数はどちらも正の整数である。正の式は相手の負の係数の絶対値
                // （−c）、負の式は相手の正の係数（a）を掛ける。負の係数の負号が
                // 最小値なら保存幅の外なので、飽和させずに止める。最大公約数で
                // 割ると、同じ鍵を消したまま保存幅を超えにくくなる。
                let positive_multiplier = represented(neg(negative_coefficient, PHASE, meter)?)?;
                let negative_multiplier = positive_coefficient;
                meter.work(PHASE, Operation::CompareWord)?;
                if positive_multiplier <= 0 {
                    return Err(ProofStop::Malformed);
                }
                meter.work(PHASE, Operation::CompareWord)?;
                if negative_multiplier <= 0 {
                    return Err(ProofStop::Malformed);
                }
                let (positive_multiplier, negative_multiplier) =
                    reduce_multipliers(positive_multiplier, negative_multiplier, meter)?;
                let combined = combine(
                    positive_row,
                    negative_row,
                    positive_multiplier,
                    negative_multiplier,
                    meter,
                )?;

                // 同じ式が既にあるなら作り直さず、その位置を次の段へ運ぶ。
                let form = (combined.coefficients.clone(), combined.bound);
                if optimized {
                    for _ in &combined.coefficients {
                        meter.work(PHASE, Operation::Element)?;
                    }
                }
                if optimized && let Some(&existing) = row_by_form.get(&form) {
                    if combined.all_zero && combined.bound < 0 {
                        return Ok(EliminateOutcome::Contradiction(existing));
                    }
                    if combined.all_zero {
                        continue;
                    }
                    let mut present = false;
                    for &candidate in &next {
                        meter.work(PHASE, Operation::Node)?;
                        if candidate == existing {
                            present = true;
                            break;
                        }
                    }
                    if !present {
                        meter.work(PHASE, Operation::Element)?;
                        next.push(existing);
                    }
                    continue;
                }

                if combined.all_zero {
                    // 零係数の式は、上端が負なら矛盾、非負なら恒真である。
                    meter.work(PHASE, Operation::CompareWord)?;
                    if combined.bound < 0 {
                        let row = u32::try_from(rows.len()).map_err(|_| ProofStop::Malformed)?;
                        meter.work(PHASE, Operation::Element)?;
                        rows.push(Row {
                            coefficients: combined.coefficients,
                            bound: combined.bound,
                            origin: Some(Origin::Combine {
                                positive: *positive,
                                negative: *negative,
                                positive_multiplier,
                                negative_multiplier,
                            }),
                            fact: None,
                        });
                        return Ok(EliminateOutcome::Contradiction(row));
                    }
                    // 恒真の組は捨てる。作った仕事は上で数えてある。
                    continue;
                }

                let row = u32::try_from(rows.len()).map_err(|_| ProofStop::Malformed)?;
                meter.work(PHASE, Operation::Element)?;
                rows.push(Row {
                    coefficients: combined.coefficients,
                    bound: combined.bound,
                    origin: Some(Origin::Combine {
                        positive: *positive,
                        negative: *negative,
                        positive_multiplier,
                        negative_multiplier,
                    }),
                    fact: None,
                });
                if optimized {
                    row_by_form.insert(form, row);
                }
                meter.work(PHASE, Operation::Element)?;
                next.push(row);
            }
        }
        current = next;
    }

    // 全ての鍵を消した後に残った式は、消去した鍵の係数が全て 0 になっているはずで
    // ある。残っていれば記録が壊れているので止める。上端が負なら矛盾として返す。
    for row_index in &current {
        let position = usize::try_from(*row_index).map_err(|_| ProofStop::Malformed)?;
        let row = rows.get(position).ok_or(ProofStop::Malformed)?;
        for key in active {
            let key_index = usize::try_from(*key).map_err(|_| ProofStop::Malformed)?;
            let coefficient = *row
                .coefficients
                .get(key_index)
                .ok_or(ProofStop::Malformed)?;
            meter.work(PHASE, Operation::CompareWord)?;
            if coefficient != 0 {
                return Err(ProofStop::Malformed);
            }
        }
        meter.work(PHASE, Operation::CompareWord)?;
        if row.bound < 0 {
            return Ok(EliminateOutcome::Contradiction(*row_index));
        }
    }
    Ok(EliminateOutcome::Feasible(Eliminated {
        stages,
        current,
        order,
        optimized,
    }))
}

/// 正の乗数二つの最大公約数を求め、両方をその値で割る。
///
/// どちらかが 1 なら最大公約数は 1 なので、ユークリッドの互除法を省く。
/// 割り切れることは最大公約数の定義で保たれるが、内部の不具合を隠さないよう
/// 剰余で確かめる。最大公約数の計算と二つの割り算を数える。
fn reduce_multipliers<S: ActionSink>(
    positive: i128,
    negative: i128,
    meter: &mut StepMeter<'_, S>,
) -> Result<(i128, i128), ProofStop> {
    meter.work(PHASE, Operation::CompareWord)?;
    if positive == 1 || negative == 1 {
        return Ok((positive, negative));
    }
    let divisor = integer::gcd_with(
        positive.unsigned_abs(),
        negative.unsigned_abs(),
        PHASE,
        meter,
    )?;
    let divisor = i128::try_from(divisor).map_err(|_| ProofStop::Malformed)?;
    meter.work(PHASE, Operation::CompareWord)?;
    if divisor <= 1 {
        return Ok((positive, negative));
    }
    let reduced_positive = divide_exact(positive, divisor, meter)?;
    let reduced_negative = divide_exact(negative, divisor, meter)?;
    Ok((reduced_positive, reduced_negative))
}

/// 割り切れることを確かめながら、固定幅で割る。
fn divide_exact<S: ActionSink>(
    value: i128,
    divisor: i128,
    meter: &mut StepMeter<'_, S>,
) -> Result<i128, ProofStop> {
    meter.work(PHASE, Operation::Divide)?;
    let quotient = value.checked_div(divisor).ok_or(ProofStop::Malformed)?;
    meter.work(PHASE, Operation::Divide)?;
    let remainder = value.checked_rem(divisor).ok_or(ProofStop::Malformed)?;
    meter.work(PHASE, Operation::CompareWord)?;
    if remainder != 0 {
        return Err(ProofStop::Malformed);
    }
    Ok(quotient)
}

/// 正の式と負の式を、正の整数の乗数で結合する。
///
/// 消す鍵の係数は 0 になり、残りの係数と上端は二つの式の乗数和になる。係数の積と
/// 和は固定幅の一演算として数える。零係数の判定は、作った係数をその場で比べる。
fn combine<S: ActionSink>(
    positive: &Row,
    negative: &Row,
    positive_multiplier: i128,
    negative_multiplier: i128,
    meter: &mut StepMeter<'_, S>,
) -> Result<Combined, ProofStop> {
    let mut coefficients: Vec<i128> = Vec::new();
    let mut all_zero = true;
    let mut index: usize = 0;
    while let Some(left) = positive.coefficients.get(index) {
        let Some(right) = negative.coefficients.get(index) else {
            // 二つの式の幅はどちらも鍵の数で作るので、食い違えば内部の不具合である。
            return Err(ProofStop::Malformed);
        };
        let first = represented(binary(
            Binary::Mul,
            *left,
            positive_multiplier,
            PHASE,
            meter,
        )?)?;
        let second = represented(binary(
            Binary::Mul,
            *right,
            negative_multiplier,
            PHASE,
            meter,
        )?)?;
        let sum = represented(binary(Binary::Add, first, second, PHASE, meter)?)?;
        meter.work(PHASE, Operation::CompareWord)?;
        if sum != 0 {
            all_zero = false;
        }
        meter.work(PHASE, Operation::Element)?;
        coefficients.push(sum);
        index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
    }
    if index != negative.coefficients.len() {
        return Err(ProofStop::Malformed);
    }
    let first = represented(binary(
        Binary::Mul,
        positive.bound,
        positive_multiplier,
        PHASE,
        meter,
    )?)?;
    let second = represented(binary(
        Binary::Mul,
        negative.bound,
        negative_multiplier,
        PHASE,
        meter,
    )?)?;
    let bound = represented(binary(Binary::Add, first, second, PHASE, meter)?)?;
    Ok(Combined {
        coefficients,
        bound,
        all_zero,
    })
}

/// 親の式を、閉じる根拠に使った式として印し、親を辿る待ちへ積む。
///
/// 既に印した親は積まない。親の位置が行の範囲の外なら、行の記録が壊れているので
/// `Malformed` で止める。
fn mark_parent<S: ActionSink>(
    parent: u32,
    used: &mut [bool],
    pending: &mut Vec<u32>,
    meter: &mut StepMeter<'_, S>,
) -> Result<(), ProofStop> {
    let parent_position = usize::try_from(parent).map_err(|_| ProofStop::Malformed)?;
    let seen = used
        .get(parent_position)
        .copied()
        .ok_or(ProofStop::Malformed)?;
    meter.work(PHASE, Operation::CompareWord)?;
    if seen {
        return Ok(());
    }
    match used.get_mut(parent_position) {
        Some(slot) => *slot = true,
        None => return Err(ProofStop::Malformed),
    }
    meter.work(PHASE, Operation::Element)?;
    pending.push(parent);
    Ok(())
}

/// 矛盾の式から、その式を作った組の連鎖だけを証明書に書く。
///
/// 使った式を親へ辿って印を付け、番号の小さい順に `Derive` の節を積む。親の番号は
/// 子より小さいので、番号の順に書けば子の事実が先に現れる。導出した式の位置は
/// `next_fact` から作った順に一つずつ進める。最後の式の位置を `CloseLinear` が読む。
fn close_with_row<S: ActionSink>(
    contradiction: u32,
    rows: &[Row],
    next_fact: u32,
    tree: &mut CertificateTree,
    meter: &mut StepMeter<'_, S>,
    measures: &mut ProofMeasures,
) -> Result<RefIx, ProofStop> {
    let Ok(contradiction_index) = usize::try_from(contradiction) else {
        return Err(ProofStop::Malformed);
    };
    if contradiction_index >= rows.len() {
        return Err(ProofStop::Malformed);
    }

    // 使った式の印と、証明書の事実としての位置。行の数だけ一つずつ確保する。
    let mut used: Vec<bool> = Vec::new();
    let mut positions: Vec<Option<u32>> = Vec::new();
    for _ in 0..rows.len() {
        meter.work(PHASE, Operation::Element)?;
        used.push(false);
        meter.work(PHASE, Operation::Element)?;
        positions.push(None);
    }
    match used.get_mut(contradiction_index) {
        Some(slot) => *slot = true,
        None => return Err(ProofStop::Malformed),
    }
    let mut pending: Vec<u32> = Vec::new();
    meter.work(PHASE, Operation::Element)?;
    pending.push(contradiction);

    // 矛盾の式から親を辿り、閉じる根拠に使った式だけを印す。
    while let Some(index) = pending.pop() {
        meter.work(PHASE, Operation::Node)?;
        let position = usize::try_from(index).map_err(|_| ProofStop::Malformed)?;
        let row = rows.get(position).ok_or(ProofStop::Malformed)?;
        let Some(origin) = &row.origin else {
            continue;
        };
        match origin {
            Origin::Combine {
                positive, negative, ..
            } => {
                mark_parent(*positive, &mut used, &mut pending, meter)?;
                mark_parent(*negative, &mut used, &mut pending, meter)?;
            }
            Origin::Round { source, .. } => {
                mark_parent(*source, &mut used, &mut pending, meter)?;
            }
        }
    }

    // 使った式を番号の小さい順に書き出す。親の位置は先に決まっている。
    let mut next_position = next_fact;
    let mut steps: Vec<LinearStep> = Vec::new();
    let mut index: usize = 0;
    while index < rows.len() {
        let used_here = used.get(index).copied().ok_or(ProofStop::Malformed)?;
        meter.work(PHASE, Operation::CompareWord)?;
        if !used_here {
            index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
            continue;
        }
        meter.work(PHASE, Operation::Node)?;
        let row = rows.get(index).ok_or(ProofStop::Malformed)?;
        match &row.origin {
            None => {
                let Some(fact) = row.fact else {
                    return Err(ProofStop::Malformed);
                };
                match positions.get_mut(index) {
                    Some(slot) => *slot = Some(fact),
                    None => return Err(ProofStop::Malformed),
                }
            }
            Some(Origin::Combine {
                positive,
                negative,
                positive_multiplier,
                negative_multiplier,
            }) => {
                let left = positions
                    .get(usize::try_from(*positive).map_err(|_| ProofStop::Malformed)?)
                    .copied()
                    .flatten()
                    .ok_or(ProofStop::Malformed)?;
                let right = positions
                    .get(usize::try_from(*negative).map_err(|_| ProofStop::Malformed)?)
                    .copied()
                    .flatten()
                    .ok_or(ProofStop::Malformed)?;
                match positions.get_mut(index) {
                    Some(slot) => *slot = Some(next_position),
                    None => return Err(ProofStop::Malformed),
                }
                let mut coefficients: Vec<i128> = Vec::new();
                for coefficient in &row.coefficients {
                    meter.work(PHASE, Operation::Element)?;
                    coefficients.push(*coefficient);
                }
                meter.work(PHASE, Operation::Element)?;
                meter.work(PHASE, Operation::Element)?;
                steps.push(LinearStep::Combine {
                    terms: vec![(left, *positive_multiplier), (right, *negative_multiplier)],
                    expected: Linear {
                        coefficients,
                        bound: row.bound,
                    },
                });
                next_position = next_position.checked_add(1).ok_or(ProofStop::Malformed)?;
            }
            Some(Origin::Round { source, divisor }) => {
                let from = positions
                    .get(usize::try_from(*source).map_err(|_| ProofStop::Malformed)?)
                    .copied()
                    .flatten()
                    .ok_or(ProofStop::Malformed)?;
                match positions.get_mut(index) {
                    Some(slot) => *slot = Some(next_position),
                    None => return Err(ProofStop::Malformed),
                }
                let mut coefficients: Vec<i128> = Vec::new();
                for coefficient in &row.coefficients {
                    meter.work(PHASE, Operation::Element)?;
                    coefficients.push(*coefficient);
                }
                meter.work(PHASE, Operation::Element)?;
                meter.work(PHASE, Operation::Element)?;
                steps.push(LinearStep::Round {
                    source: from,
                    divisor: *divisor,
                    expected: Linear {
                        coefficients,
                        bound: row.bound,
                    },
                });
                next_position = next_position.checked_add(1).ok_or(ProofStop::Malformed)?;
            }
        }
        index = index.checked_add(1).ok_or(ProofStop::Malformed)?;
    }

    // 根を辿る順は、最後に作った式ほど先である。最後の式を読む `CloseLinear` から
    // 積み、導出を後ろから包むと、実行の順が番号の小さい式からになる。
    let close_position = positions
        .get(contradiction_index)
        .copied()
        .flatten()
        .ok_or(ProofStop::Malformed)?;
    let Ok(derived) = u64::try_from(steps.len()) else {
        return Err(ProofStop::Malformed);
    };
    let mut current =
        match tree.push_refutation(RefutationNode::CloseLinear(close_position), meter)? {
            Ok(index) => index,
            Err(_) => return Err(ProofStop::Malformed),
        };
    while let Some(step) = steps.pop() {
        current = match tree.push_refutation(RefutationNode::Derive(step, current), meter)? {
            Ok(index) => index,
            Err(_) => return Err(ProofStop::Malformed),
        };
    }
    measures.appended_facts = measures.appended_facts.saturating_add(derived);
    measures.generated_constraints = measures.generated_constraints.saturating_add(derived);
    measures.certificate_nodes = tree.node_count();
    Ok(current)
}
