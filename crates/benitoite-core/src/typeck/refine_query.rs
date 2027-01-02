//! 型の値域の事実と、型の篩の前提（設計書 01-12「Refinement normal forms and constraint interpretation」）。
//!
//! Lean の `Ty.carrierFacts` は、芯の七整数型と Byte の上下限を自己変数 0 に対する
//! 二つの述語で表し、Decimal では `decimalRepresented 0` を一つ返す。`Ty.assume` は
//! 値域の事実に篩の述語を連ねる。Lean の `Ty.assume` は継続型で空列を返すが、この
//! 処理系の `Ty` は継続型を値の型として持たない（`resume` の型は節の結果型であり、
//! 継続は値の文脈に現れない）。
//!
//! `leaf_query` は、型検査が残した篩の義務の頂上の篩から、Lean の
//! `assumptions Γ Φ a` の形の葉の問い合わせを作る。値の文脈の型の値域の事実と篩は
//! すべて前提へ入れ、捨てない（設計書 01-12「Surface checking and acceptance with refinements」）。
//!
//! 型検査の側の写しは steps を数えない。問い合わせを作る仕事は判定の手続きの外に
//! あり、数えるのは判定の入口の入力の走査である（設計書 01-12「Refinement coefficients and primitive-operation
//! accounting」）。

use super::decls::sort_of_ty;
use super::refine_check::{LeafKind, SubtypeSite};
use super::{OutCtxEntry, ProofSteps, RefineOutcome};
use crate::base::{BindingId, BindingMap};
use crate::proof::query::{LogicQuery, QueryError, StepLimit, VarSorts};
use crate::types::builtin::BuiltinTypeId as B;
use crate::types::refine::{self, Pred, Term, TermVar, ValueEnv};
use crate::types::{Ty, TyCon};

/// 型の値域の事実（Lean の `Ty.carrierFacts`）。
///
/// 芯が七種の整数型なら自己変数 0 の上下限を二つ、Byte なら 0 と 255 の上下限を
/// 二つ、Decimal なら `decimalRepresented 0` を一つ返す。その他の芯は空列を返す。
/// 篩型では芯の事実を返し、篩の述語は含めない（設計書 01-12「Refinement normal forms and constraint
/// interpretation」）。
pub fn carrier_facts(ty: &Ty) -> Vec<Pred> {
    let Ty::Con(TyCon::Builtin(id), args, _) = core(ty) else {
        return Vec::new();
    };
    // 型引数を持つ組み込み（List など）は Lean の `.base` ではない。
    if !args.is_empty() {
        return Vec::new();
    }
    match *id {
        B::INTEGER => integer_bounds(i128::from(i64::MIN), i128::from(i64::MAX)),
        B::INTEGER8 => integer_bounds(i128::from(i8::MIN), i128::from(i8::MAX)),
        B::INTEGER16 => integer_bounds(i128::from(i16::MIN), i128::from(i16::MAX)),
        B::INTEGER32 => integer_bounds(i128::from(i32::MIN), i128::from(i32::MAX)),
        B::UNSIGNED_INTEGER16 => integer_bounds(0, i128::from(u16::MAX)),
        B::UNSIGNED_INTEGER32 => integer_bounds(0, i128::from(u32::MAX)),
        B::UNSIGNED_INTEGER64 => integer_bounds(0, i128::from(u64::MAX)),
        B::BYTE => integer_bounds(0, i128::from(u8::MAX)),
        B::DECIMAL => vec![Pred::DecimalRepresented(self_var())],
        _ => Vec::new(),
    }
}

/// 型の篩の前提（Lean の `Ty.assume`）。
///
/// 値域の事実に、篩型の述語を連言の葉の順に連ねる。`Ty::refined` が入れ子の篩を
/// 一つの連言へ平坦化するので、篩の述語は一つの `Pred` から葉を取り出す
/// （設計書 01-12「Refinement normal forms and constraint interpretation」）。
pub fn assume(ty: &Ty) -> Vec<Pred> {
    CarrierFacts::Include.assume(ty)
}

#[derive(Clone, Copy)]
enum CarrierFacts {
    Include,
    Omit,
}

impl CarrierFacts {
    fn assume(self, ty: &Ty) -> Vec<Pred> {
        let mut facts = match self {
            Self::Include => carrier_facts(ty),
            Self::Omit => Vec::new(),
        };
        if let Ty::Refined(refined) = ty {
            refine::extend_conjuncts(&mut facts, refined.pred());
        }
        facts
    }
}

/// 関数の `@proofSteps` を steps の上限へ写す（設計書 01-12「Surface checking and acceptance
/// with refinements」）。
///
/// `def` の宣言に指定があれば、その値と元位置を `LimitSource::Function` として
/// 継承した上限より優先する。指定が無ければ継承した上限をそのまま返す。0 の指定は
/// 構文解析が断るはずの値なので、既定値へ落とさず `QueryError::ZeroFunctionLimit`
/// として返す。`proof` を `typeck` に依存させないため、指定の引き当てはこの写しが
/// 行い、`StepLimit::for_function` へ値と元位置だけを渡す。
pub fn function_limit(
    proof_steps: &BindingMap<ProofSteps>,
    def: BindingId,
    inherited: StepLimit,
) -> Result<StepLimit, QueryError> {
    let function = proof_steps.get(def).map(|steps| (steps.value, steps.span));
    StepLimit::for_function(function, inherited)
}

/// 篩を除いた芯。`Ty::refined` が基を芯へ平坦化するが、規約に依らず辿る。
fn core(mut ty: &Ty) -> &Ty {
    while let Ty::Refined(refined) = ty {
        ty = refined.base();
    }
    ty
}

/// 自己変数 0 の項。
fn self_var() -> Term {
    Term::Var(TermVar::Bound(0))
}

/// Lean の `integerBounds`。下端の比較を先に、上端の比較を後にする。
fn integer_bounds(lo: i128, hi: i128) -> Vec<Pred> {
    vec![
        Pred::Le(Term::Integer(lo), self_var()),
        Pred::Le(self_var(), Term::Integer(hi)),
    ]
}

/// 義務の頂上の篩から作った問い合わせの形。
///
/// 行き先の型のどこにも篩を持たない義務は `NoRefinement`、頂上の基の型が値の型と
/// 一致しない義務（型引数や関数型の中の篩を含む）は `NeedsDecomposition` であり、
/// どちらも受理ではない。構造の分解は型検査の側の上位の段が行う（設計書 01-12
/// 「Surface checking and acceptance with refinements」）。
///
/// `LogicQuery` は `Leaf` だけが持ち、他の二つの構成子はデータを持たない。`Leaf` の
/// 欄を直接持つと enum が他の構成子より 200 バイトを超えて大きくなるので箱に入れる。
/// 箱の確保は問い合わせという要素を作る仕事の一部であり、作る要素の生成を数える
/// 既存の計上の扱いに従う（この写しは判定の手続きの外にあり steps を数えない。
/// モジュールの冒頭と設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
#[derive(Clone, PartialEq, Debug)]
pub enum QueryShape {
    /// 頂上の篩の葉の問い合わせ。
    Leaf(Box<LogicQuery>),
    /// 行き先の型のどこにも篩を持たない（義務ではない）。
    NoRefinement,
    /// 構造の分解が要る。受理ではない。
    NeedsDecomposition,
}

/// `RefineOutcome` の頂上の篩から葉の問い合わせを作る（Lean の `assumptions Γ Φ a`）。
///
/// 行き先 `to` が篩型 `refinement(v: T) where q` のときだけ問い合わせを作る。値の型 `from` が基の型
/// `T` と等しければ導入（`introduce`）の葉、`from` が同じ基の篩型 `refinement(v: T) where p` なら
/// 篩どうしの含意（`refine`）の葉である。どちらでもない形は、頂上の構成子だけを
/// 比べて受理せず `NeedsDecomposition` を返す。行き先の型のどこにも篩を持たない
/// ときだけ `NoRefinement` を返す（設計書 01-12「Surface checking and acceptance with refinements」）。
///
/// 前提の並びは Lean に合わせる。`introduce` は `assumptions Γ Φ a`、`refine` は
/// `p :: assumptions Γ Φ a` であり、`assumptions` は `a.assume ++ (Γ.facts ++ Φ).map
/// Pred.lift` である。この処理系の文脈は値の束縛を `TermVar::Local` と
/// `TermVar::ArgSlot` で指すので、`Γ.facts` は各節の型の値域の事実と篩の自己を
/// その節の変数へ開いて作る。
pub fn leaf_query(outcome: &RefineOutcome) -> Result<QueryShape, QueryError> {
    let Ty::Refined(target) = &outcome.to else {
        // 頂上が篩でなくても、型引数や関数型の中に篩があれば構造の分解が要る。
        // 「義務ではない」と言えるのは、行き先の型のどこにも篩が無いときだけである
        // （設計書 01-12「Surface checking and acceptance with refinements」）。
        return Ok(if outcome.to.has_refinement() {
            QueryShape::NeedsDecomposition
        } else {
            QueryShape::NoRefinement
        });
    };
    let base = target.base();
    let goal = target.pred();
    // 値の型が基と等しければ導入、同じ基の篩型なら篩どうしの含意である。基の型を
    // 比べるのは、値の型と行き先の基の型が同じでなければ `T ≤ T` を使えないためで
    // ある。構造の分解（型引数・関数型・データ型の変性）はこの写しの外で行う。
    let from_refinement = match &outcome.from {
        Ty::Refined(from) => {
            if from.base() != base {
                return Ok(QueryShape::NeedsDecomposition);
            }
            Some(from.pred())
        }
        from @ (Ty::Con(..) | Ty::Fn(..) | Ty::Param(..) | Ty::App(..) | Ty::Rigid { .. }) => {
            if from != base {
                return Ok(QueryShape::NeedsDecomposition);
            }
            None
        }
    };
    let mut premises = Vec::new();
    // Lean の `refine` の葉は、内側の篩 `p` を `assumptions` の前に置く。
    if let Some(pred) = from_refinement {
        premises.push(pred.clone());
    }
    premises.extend(assume(base));

    let mut sorts = VarSorts::new();
    insert_value(&mut sorts, TermVar::Bound(0), base)?;
    // `Φ`（事実の節）は Lean の `(Γ.facts ++ Φ).map Pred.lift` の後半に当たる。
    // 文脈の型の事実（前半）の後ろへ、Lean の Φ の順に並べて置く（`phi_order`）。
    let mut facts: Vec<(Pred, bool)> = Vec::new();
    for entry in &outcome.ctx {
        match entry {
            OutCtxEntry::Binding { binding, ty } => {
                let var = TermVar::Local(*binding);
                open_facts(ty, &Term::Var(var.clone()), &mut premises)?;
                // 本体の述語は局所の値を `Local` で指す。同じ値の sort を引ける
                // ようにする（文脈の型の篩を捨てない）。
                insert_value(&mut sorts, var, ty)?;
            }
            OutCtxEntry::Arg { call, index, ty } => {
                let var = TermVar::ArgSlot {
                    call: *call,
                    index: *index,
                };
                open_facts(ty, &Term::Var(var.clone()), &mut premises)?;
                // 呼び出しの引数の値は `ArgSlot` で指す。sort は `SortCtx::arg_slot`
                // から引けるようにする。
                insert_value(&mut sorts, var, ty)?;
            }
            OutCtxEntry::Fact { pred, append } => {
                // Lean の `Φ` の番号は値の文脈の位置であり、問い合わせの自己
                // （番号 0）を空けるために `Pred.lift` で一つ上げる。
                let Some(lifted) = pred.shift(1, 0) else {
                    return Err(QueryError::OpenContext);
                };
                facts.push((lifted, *append));
            }
        }
    }
    premises.extend(phi_order(facts));

    Ok(QueryShape::Leaf(Box::new(LogicQuery {
        premises,
        goal: goal.clone(),
        sorts,
    })))
}

/// `SubtypeSite` を葉の問い合わせへ写す（Lean の `assumptions Γ Φ a`）。
///
/// 番号の規約は設計書 02-05「Structural decomposition of refinement obligations」のとおりである。束縛が n 個の葉の問い合わせでは、
/// 自己を `Bound(0)`、`binders[i]` の値を `Bound(n − i)` とする（最も内側の引数が
/// `Bound(1)`、最も外側が `Bound(n)`）。深さ d の型の中の `Bound(o)`（`o ≧ 1`）は
/// `Bound(o + n − d)` へ移し、外の文脈の `Fact` の述語は自己の分と合わせて n + 1 だけ
/// 持ち上げる（Lean の `Ctx.extend` と `telescopeFuel`）。
///
/// 導入の葉は Lean の `introduce` と同じく行き先の基の型の事実を前提にし、篩の葉は
/// `refine` と同じく元の型の篩を先に置いてから元の基の型の事実を続ける。`binders` が
/// 空なら `leaf_query` の `Leaf` と同じ問い合わせになる。
pub fn site_query(outcome: &RefineOutcome, site: &SubtypeSite) -> Result<LogicQuery, QueryError> {
    site_query_with(outcome, site, CarrierFacts::Include)
}

/// 篩と文脈の事実を優先して示すため、型の値域に由来する前提だけを除く。利用者が
/// 同じ上下限を篩に書いた場合は残す（設計書 02-10「Refinement decision diagnostics」）。
pub(super) fn site_diagnostic_facts(
    outcome: &RefineOutcome,
    site: &SubtypeSite,
) -> Result<Vec<Pred>, QueryError> {
    site_query_with(outcome, site, CarrierFacts::Omit).map(|query| query.premises)
}

fn site_query_with(
    outcome: &RefineOutcome,
    site: &SubtypeSite,
    carrier: CarrierFacts,
) -> Result<LogicQuery, QueryError> {
    let Ty::Refined(target) = &site.to else {
        // 分解が作る葉の行き先は必ず篩型である。形が違うのは呼び出し側の不具合なので、
        // 問い合わせをでっち上げずに断る（受理を広げない側）。
        return Err(QueryError::OpenContext);
    };
    let (base, refinement) = match site.kind {
        LeafKind::Introduce => match &site.from {
            // 導入の葉の値の側は篩を持たない基の型である（Lean の `introduce` は
            // `a → refined a q`）。篩型が来たら分解の種類の取り違えである。
            Ty::Refined(_) => return Err(QueryError::OpenContext),
            Ty::Con(..) | Ty::Fn(..) | Ty::Param(..) | Ty::App(..) | Ty::Rigid { .. } => {
                (target.base(), None)
            }
        },
        LeafKind::Refine => match &site.from {
            // 篩どうしの葉は Lean の `refine` と同じく、元の基の型の事実を前提にする。
            // 行き先の基の型ではなく元の基の型を読むのは、Lean が
            // `assumptions Γ Φ x`（x は元の基の型）を渡すためである。
            Ty::Refined(from) => (from.base(), Some(from.pred())),
            Ty::Con(..) | Ty::Fn(..) | Ty::Param(..) | Ty::App(..) | Ty::Rigid { .. } => {
                return Err(QueryError::OpenContext);
            }
        },
    };
    let n = u32::try_from(site.binders.len()).map_err(|_| QueryError::OpenContext)?;
    let lifted_facts = n.checked_add(1).ok_or(QueryError::OpenContext)?;

    let mut premises = Vec::new();
    // Lean の `refine` の葉は、元の篩 `p` を `assumptions` の前に置く。
    if let Some(refinement) = refinement {
        premises.push(refinement.clone());
    }
    premises.extend(carrier.assume(base));

    let mut sorts = VarSorts::new();
    insert_value(&mut sorts, TermVar::Bound(0), base)?;
    // `Γ.facts` は文脈の先頭（最も内側の束縛）から順に事実を並べる。束縛は外側が先に
    // 積まれるので、逆順（最も内側の `binders[n−1]` から）に読む。
    for (index, binder) in site.binders.iter().enumerate().rev() {
        let depth = u32::try_from(index).map_err(|_| QueryError::OpenContext)?;
        // `site.binders[i]` の最終の番号は `Bound(n − i)` である。深さの差と番号は
        // 同じ値になる（i は binders の位置で、n より小さい）。
        let number = n.checked_sub(depth).ok_or(QueryError::OpenContext)?;
        let shifted = binder
            .shift_values(number, 0)
            .ok_or(QueryError::OpenContext)?;
        let var = TermVar::Bound(number);
        insert_value(&mut sorts, var.clone(), &shifted)?;
        // 束縛の型の中の番号は、前の束縛を指す `Bound(1..=n)` を残してよい。
        open_facts_within(&shifted, &Term::Var(var), Some(n), &mut premises, carrier)?;
    }
    // 外の文脈の節は Lean の `Ctx.extend` で n 回移されている。自己は `Local`・
    // `ArgSlot` に開くので、残る `Bound` は本体の文脈が指せない外の値であり、断る。
    // 事実の節は型の事実の後ろへまとめる（Lean の `Γ.facts ++ Φ` の順）。
    let mut site_facts: Vec<(Pred, bool)> = Vec::new();
    for entry in &outcome.ctx {
        match entry {
            OutCtxEntry::Binding { binding, ty } => {
                let shifted = ty.shift_values(n, 0).ok_or(QueryError::OpenContext)?;
                let var = TermVar::Local(*binding);
                insert_value(&mut sorts, var.clone(), &shifted)?;
                open_facts_within(&shifted, &Term::Var(var), None, &mut premises, carrier)?;
            }
            OutCtxEntry::Arg { call, index, ty } => {
                let shifted = ty.shift_values(n, 0).ok_or(QueryError::OpenContext)?;
                let var = TermVar::ArgSlot {
                    call: *call,
                    index: *index,
                };
                insert_value(&mut sorts, var.clone(), &shifted)?;
                open_facts_within(&shifted, &Term::Var(var), None, &mut premises, carrier)?;
            }
            OutCtxEntry::Fact { pred, append } => {
                // Lean の `Φ.map Pred.lift` の n 回と `assumptions` の lift の一回を
                // 合わせて n + 1 だけ持ち上げる。
                let lifted = pred.shift(lifted_facts, 0).ok_or(QueryError::OpenContext)?;
                site_facts.push((lifted, *append));
            }
        }
    }
    premises.extend(phi_order(site_facts));

    Ok(LogicQuery {
        premises,
        goal: target.pred().clone(),
        sorts,
    })
}

/// 枝の事実の問い合わせ（Lean の `S/CheckInfer.lean` の `branchProofs`）。
///
/// 型 `t` の値（自己、番号 0）が `value` である下で `goal` を示す。前提は Lean と同じく
/// `(Γ.extend t).facts ++ boolCond (var 0) value :: Φ.map lift` の順（`t` の `Ty.assume`、
/// 文脈の型の事実、自己の値、事実の節）、結論は `goal.shiftV 1 0` である。
pub fn branch_query(
    ctx: &[OutCtxEntry],
    t: &Ty,
    value: bool,
    goal: &Pred,
) -> Result<LogicQuery, QueryError> {
    let mut premises = assume(t);
    let mut sorts = VarSorts::new();
    insert_value(&mut sorts, TermVar::Bound(0), core(t))?;
    let mut facts: Vec<(Pred, bool)> = Vec::new();
    for entry in ctx {
        match entry {
            OutCtxEntry::Binding { binding, ty } => {
                let var = TermVar::Local(*binding);
                insert_value(&mut sorts, var.clone(), ty)?;
                open_facts(ty, &Term::Var(var), &mut premises)?;
            }
            OutCtxEntry::Arg { call, index, ty } => {
                let var = TermVar::ArgSlot {
                    call: *call,
                    index: *index,
                };
                insert_value(&mut sorts, var.clone(), ty)?;
                open_facts(ty, &Term::Var(var), &mut premises)?;
            }
            OutCtxEntry::Fact { pred, append } => {
                let lifted = pred.shift(1, 0).ok_or(QueryError::OpenContext)?;
                facts.push((lifted, *append));
            }
        }
    }
    premises.push(Pred::Compare {
        sort: refine::Sort::Boolean,
        op: refine::Comparison::Eq,
        left: Term::Var(TermVar::Bound(0)),
        right: Term::Boolean(value),
    });
    premises.extend(phi_order(facts));
    Ok(LogicQuery {
        premises,
        goal: goal.shift(1, 0).ok_or(QueryError::OpenContext)?,
        sorts,
    })
}

/// 値の項の頂上の述語の問い合わせ（Lean の `S/CheckInfer.lean` の `coerceExpr` の
/// `E_Refine`）。
///
/// 行き先 `to` の頂上の篩 `q` について、前提を `Γ.facts ++ Φ`（自己を含めない）、
/// 結論を `q.open(value)` にする。値の項を開くと、Lean は `Pred.open` と同じく自己の
/// 番号 0 を値に置き換え、外の番号を一つ戻す。前提に値の型の値域の事実を入れないのは、
/// この問い合わせが値そのものについての問い合わせであり、値の型への適合は別の葉
/// （`decompose` の基の型への適合）が検査するためである。
///
/// 行き先の頂上が篩でない、又は義務が値の項を持たないなら `Ok(None)`。この問い合わせ
/// だけでは受理しない。
pub fn value_query(outcome: &RefineOutcome) -> Result<Option<LogicQuery>, QueryError> {
    value_query_with(outcome, CarrierFacts::Include)
}

/// 値の項の経路でも、表示に使う前提には型の値域の事実を入れない
/// （設計書 02-10「Refinement decision diagnostics」）。
pub(super) fn value_diagnostic_facts(
    outcome: &RefineOutcome,
) -> Result<Option<Vec<Pred>>, QueryError> {
    value_query_with(outcome, CarrierFacts::Omit).map(|query| query.map(|query| query.premises))
}

fn value_query_with(
    outcome: &RefineOutcome,
    carrier: CarrierFacts,
) -> Result<Option<LogicQuery>, QueryError> {
    let Some(value) = outcome.value.as_ref() else {
        return Ok(None);
    };
    let Ty::Refined(target) = &outcome.to else {
        return Ok(None);
    };
    // Lean の `p.open t`。番号 0 を値に置き換え、番号 j+1 を j へ戻す。
    let goal = target.pred().bind(&ValueEnv {
        images: vec![Some(value.clone())],
        shift_rest: 0,
    });
    if has_bound_var(&goal) {
        // 本体の文脈の値は `Local`・`ArgSlot` で表す。値の項を開いた後に束縛の番号が
        // 残るのは、この写しが指せない外の値であり、番号を勝手に読み替えない。
        return Err(QueryError::OpenContext);
    }

    let (premises, sorts) = context_premises(&outcome.ctx, carrier)?;
    Ok(Some(LogicQuery {
        premises,
        goal,
        sorts,
    }))
}

/// 義務の文脈の事実（`Γ.facts ++ Φ`。自己を含めない）を、表示のために型の値域の事実を除いて作る。
/// コードの探索の検査が、葉が二つ以上の義務の事実を一度だけ示すために使う。
pub(super) fn context_diagnostic_facts(outcome: &RefineOutcome) -> Result<Vec<Pred>, QueryError> {
    context_premises(&outcome.ctx, CarrierFacts::Omit).map(|(premises, _)| premises)
}

/// 文脈の節の型の事実と事実の節を、値の項の問い合わせの前提の順（Lean の `Γ.facts ++ Φ`）に並べる。
fn context_premises(
    ctx: &[OutCtxEntry],
    carrier: CarrierFacts,
) -> Result<(Vec<Pred>, VarSorts), QueryError> {
    let mut premises = Vec::new();
    let mut sorts = VarSorts::new();
    // 事実の節は型の事実の後ろへまとめる（Lean の `Γ.facts ++ Φ` の順）。
    let mut value_facts: Vec<(Pred, bool)> = Vec::new();
    for entry in ctx {
        match entry {
            OutCtxEntry::Binding { binding, ty } => {
                let var = TermVar::Local(*binding);
                insert_value(&mut sorts, var.clone(), ty)?;
                open_facts_within(ty, &Term::Var(var), None, &mut premises, carrier)?;
            }
            OutCtxEntry::Arg { call, index, ty } => {
                let var = TermVar::ArgSlot {
                    call: *call,
                    index: *index,
                };
                insert_value(&mut sorts, var.clone(), ty)?;
                open_facts_within(ty, &Term::Var(var), None, &mut premises, carrier)?;
            }
            OutCtxEntry::Fact { pred, append } => {
                // E_Refine の前提は `Γ.facts ++ Φ` であり、`assumptions` と違って
                // 自己の分の lift をしない。
                value_facts.push((pred.clone(), *append));
            }
        }
    }
    premises.extend(phi_order(value_facts));
    Ok((premises, sorts))
}

/// 文脈の順（内側が先）の事実を Lean の Φ の順へ並べ直す。
///
/// Lean は if・`and`・`or` の事実を外側の列の後ろへ足し（`Φ ++ [pred]`）、
/// match の腕・guard・除外の事実を前に置く（`pred :: Φ`）。外側から辿り、
/// 後ろへ足す事実は末尾へ、前に置く事実は先頭へ置く。本体の根の `True` と、
/// 使えない原子で `True` に置き換わった事実は最後に置く。
fn phi_order(facts: Vec<(Pred, bool)>) -> Vec<Pred> {
    let mut deque: std::collections::VecDeque<Pred> = std::collections::VecDeque::new();
    let mut roots = Vec::new();
    for (pred, append) in facts.into_iter().rev() {
        if pred == Pred::True {
            roots.push(pred);
        } else if append {
            deque.push_back(pred);
        } else {
            deque.push_front(pred);
        }
    }
    let mut out: Vec<Pred> = deque.into_iter().collect();
    out.extend(roots);
    out
}

/// 文脈の値の変数を sort の表へ入れる。sort を持たない型（型パラメータ・関数・Reference など）の
/// 値も参照できる値として入れる。Lean の `Pred.Sorted` は列・対応・集合・データの値の位置の
/// 中の変数に `Ctx.Readable` だけを求めるので、`[seed]` のような引数の値を開いた述語を、
/// 要素の型に関わらず検査できる。sort を求める位置からの参照は従来どおり断る
/// （設計書 02-05「Connecting refinement obligations to decision」）。
fn insert_value(sorts: &mut VarSorts, var: TermVar, ty: &Ty) -> Result<(), QueryError> {
    match sort_of_ty(ty) {
        Some(sort) => sorts.insert(var, sort),
        None => {
            sorts.insert_readable(var);
            Ok(())
        }
    }
}

/// 文脈の型の事実を、その節の値の変数を自己として開いて前提へ足す。外の文脈の節は
/// 自分の外の値の番号を持てないので、開いた後に残る束縛の番号をすべて断る。
fn open_facts(ty: &Ty, var: &Term, premises: &mut Vec<Pred>) -> Result<(), QueryError> {
    open_facts_within(ty, var, None, premises, CarrierFacts::Include)
}

/// 文脈の型の事実を、その節の値の変数を自己として開いて前提へ足す。
///
/// `allowed` は開いた後に残してよい `TermVar::Bound` の番号の上限である。`None` なら
/// 一つも残してはならない。関数型の束縛の型（`site_query` の `binders`）は、前の束縛を
/// `Bound(1..=n)` で指すので上限を渡す。
///
/// Lean の `Ctx.facts` は各節の `Ty.assume` の自己（番号 0）を節の値の番号へ開き、
/// `assumptions` が `(Γ.facts ++ Φ).map Pred.lift` で外側の番号を一つ上げる。この写しは
/// 文脈の節と型の中の束縛の番号の対応を持たないので、残った番号を勝手に別の値へ
/// 読み替えず、`QueryError::OpenContext` として返す（設計書 01-12「Refinement normal forms and constraint
/// interpretation」）。
fn open_facts_within(
    ty: &Ty,
    var: &Term,
    allowed: Option<u32>,
    premises: &mut Vec<Pred>,
    carrier: CarrierFacts,
) -> Result<(), QueryError> {
    for pred in carrier.assume(ty) {
        // 自己（番号 0）を `var` に置き換え、外側の番号は問い合わせの位置のまま
        // 残す。Lean の `Pred.open` が自己の束縛を閉じ、`Pred.lift` が問い合わせの
        // 自己を空ける分を戻すのと、net で同じ写しである。
        let opened = pred.bind(&ValueEnv {
            images: vec![Some(var.clone())],
            shift_rest: 1,
        });
        if bound_out_of_range(&opened, allowed) {
            return Err(QueryError::OpenContext);
        }
        premises.push(opened);
    }
    Ok(())
}

/// 述語に、値の束縛の番号（`TermVar::Bound`）が残るか。
fn has_bound_var(pred: &Pred) -> bool {
    bound_out_of_range(pred, None)
}

/// 述語に、`allowed` を越える値の束縛の番号（`TermVar::Bound`）が残るか。
///
/// `allowed` が `None` なら、束縛の番号が一つでも残れば越える。
///
/// 連言・選言・否定の連なりと項の木は長さで積み重なるので、再帰で下りずに明示の
/// 積み重ねで辿る（AGENTS.md「再帰の深さ」）。
fn bound_out_of_range(pred: &Pred, allowed: Option<u32>) -> bool {
    let mut preds: Vec<&Pred> = vec![pred];
    let mut terms: Vec<&Term> = Vec::new();
    while let Some(pred) = preds.pop() {
        match pred {
            Pred::True | Pred::False => {}
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right) => {
                terms.push(right);
                terms.push(left);
            }
            Pred::Compare { left, right, .. } => {
                terms.push(right);
                terms.push(left);
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(value),
            Pred::And(left, right) | Pred::Or(left, right) => {
                preds.push(right);
                preds.push(left);
            }
            Pred::Not(argument) => preds.push(argument),
        }
    }
    while let Some(term) = terms.pop() {
        match term {
            Term::Var(TermVar::Bound(index)) => match allowed {
                None => return true,
                Some(limit) if *index > limit => return true,
                Some(_) => {}
            },
            Term::Var(TermVar::Local(_) | TermVar::ArgSlot { .. })
            | Term::Integer(_)
            | Term::Character(_)
            | Term::Float64(_)
            | Term::Float32(_)
            | Term::Decimal { .. }
            | Term::Boolean(_)
            | Term::Unit
            | Term::String(_)
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
            Term::Field(_, receiver)
            | Term::Measure(_, receiver)
            | Term::Neg(receiver)
            | Term::Scale(_, receiver) => terms.push(receiver),
            Term::Add(left, right) => {
                terms.push(right);
                terms.push(left);
            }
            Term::ListValue(items)
            | Term::SetValue(items)
            | Term::App {
                arguments: items, ..
            } => push_slots(&mut terms, items),
            Term::MapValue { keys, values } => {
                push_slots(&mut terms, values);
                push_slots(&mut terms, keys);
            }
            Term::DataValue { fields, .. } => push_slots(&mut terms, fields),
        }
    }
    false
}

/// 位置の並びを先頭から一つずつ数えて辿り、項を持つ位置だけを積み重ねへ移す。
/// `None` の位置も数えて次へ進む（位置と結果の対応を崩さない）。
fn push_slots<'a>(terms: &mut Vec<&'a Term>, slots: &'a [Option<Term>]) {
    for position in 0..slots.len() {
        if let Some(Some(term)) = slots.get(position) {
            terms.push(term);
        }
    }
}
