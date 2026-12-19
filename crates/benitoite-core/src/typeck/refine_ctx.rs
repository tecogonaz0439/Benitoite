//! 署名の引数の型と結果型を、本体の局所の束縛へ移す（設計書 02-05「Declaration checks」）。
//!
//! 宣言の署名は前の引数を de Bruijn の番号（`TermVar::Bound`）で参照する。本体の
//! 局所は名前解決の束縛（`TermVar::Local`）で参照するため、署名の型を本体へ入れる
//! ときに番号を局所へ置き換える。入れ子の関数型の中も `Tel` の数え方であり、
//! Lean の `Ty.bind`・`Tel.rawBind` と同じく、引数と篩の束縛を越えるごとに環境を
//! 持ち上げて写す。

use super::context::{Body, IArg, JoinRecord};
use super::infer::{IEffect, IFnTy, IRefinedTy, ITy, Reason, ValueCtxEntry, ValueCtxId};
use super::limits::{FIELD_RELATION_BUILD_LIMIT, FIELD_RELATION_BUILD_STEPS};
use super::solve::Solver;
use crate::base::{BindingId, NodeId};
use crate::proof::query::StepLimit;
use crate::syntax::ast::Pattern;
use crate::types::builtin::{BuiltinTypeId as B, RangeIndex};
use crate::types::refine::{
    Comparison, ConName, FieldRef, FloatWidth, LogicBuiltin, Measure, Pred, Sort, SortCtx,
    SymbolRef, Term, TermVar, ValueEnv, logic_sig, regex_match_sig, regex_pattern_sig,
};
use crate::types::{AdtTable, ConstValue, Ty, TyCon};

/// 署名の `index` 番目（0 から数える）の引数の型を、本体の局所の番号へ移す。
///
/// `Bound(o)`（1 ≦ o ≦ index）を、引数 `index − o` の局所 `Local(locals[index − o])`
/// へ置き換える。`Bound(0)`（篩の自己）は残す（Lean の `bindParams` と
/// `FunDecl.tel` の束縛の順）。前の引数の束縛が `locals` に揃わないときは移さない。
/// 番号を推し量って別の局所へ写すと型の意味が変わるためである。
pub(super) fn bind_param_locals(index: usize, param: &ITy, locals: &[BindingId]) -> ITy {
    let Some(previous) = locals.get(..index) else {
        return param.clone();
    };
    bind_values(param, &env_for(previous))
}

/// 署名の `index` 番目の引数の型を、前の引数の値の項へ移す。
///
/// ハンドラの節は、名前を持たない引数（`_`）にも操作の引数の値を渡す。値を
/// 局所に束縛できないこの位置では、節の引数のスロット（`ArgSlot`）を値の項に
/// する。前の引数の項が揃わないときは移さない（`bind_param_locals` と同じ）。
pub(super) fn bind_param_terms(index: usize, param: &ITy, terms: &[Term]) -> ITy {
    let Some(previous) = terms.get(..index) else {
        return param.clone();
    };
    bind_values(param, &env_for_terms(previous))
}

/// 結果型の `Bound(o)` を、節の引数の値の項へ移す（`bind_param_terms` の結果型）。
pub(super) fn bind_result_terms(ret: &ITy, terms: &[Term]) -> ITy {
    bind_values(ret, &env_for_terms(terms))
}

/// 結果型の `Bound(o)`（1 ≦ o ≦ locals.len()）を、引数 `locals.len() − o` の局所
/// `Local(locals[locals.len() − o])` へ置き換える。`Bound(0)`（篩の自己）は残す。
///
/// `locals` は署名の値の引数を宣言の順に並べたものである。呼び出し側は全ての
/// 引数の束縛が揃っていることを確かめてから渡す。
pub(super) fn bind_result_locals(ret: &ITy, locals: &[BindingId]) -> ITy {
    bind_values(ret, &env_for(locals))
}

/// 外側の値の束縛（新しい順に `BindingId`）を、本体の局所の項へ写す環境を作る。
///
/// `ValueEnv` の像の番号 0 は最も新しい外側の束縛である。`params` は宣言の順
/// （古い順）なので、逆順にして像を並べる。
fn env_for(params: &[BindingId]) -> ValueEnv {
    let mut images = Vec::with_capacity(params.len());
    for binding in params.iter().rev() {
        images.push(Some(Term::Var(TermVar::Local(*binding))));
    }
    ValueEnv {
        images,
        shift_rest: 0,
    }
}

/// 外側の値の項（宣言の順）を、環境の像（新しい順）へ写す。
fn env_for_terms(params: &[Term]) -> ValueEnv {
    let mut images = Vec::with_capacity(params.len());
    for term in params.iter().rev() {
        images.push(Some(term.clone()));
    }
    ValueEnv {
        images,
        shift_rest: 0,
    }
}

/// 型の中の値の番号を `env` の像へ置き換える（Lean の `Ty.bind` の像の作り方）。
///
/// 篩の述語は束縛を一つ越えるので、環境を一つ持ち上げてから置き換える。
/// 入れ子の関数型は `Tel` の数え方である。引数 i の型は i 個の束縛の下にあるので、
/// 環境を i 回持ち上げてから置き換える。結果型と効果は n 個（n は引数の数）の下なので
/// n 回持ち上げる（Lean の `Tel.rawBind` の `.param` が `θ.up` を使う形）。
/// 持ち上げないと、入れ子の関数型の引数どうしの参照（`Bound(1..)`）が外の引数の
/// 局所へ写る。
fn bind_values(ty: &ITy, env: &ValueEnv) -> ITy {
    match ty {
        ITy::Refined(refined) => ITy::Refined(Box::new(IRefinedTy {
            base: bind_values(&refined.base, env),
            binder: refined.binder.clone(),
            pred: crate::types::refine::SharedPred::new(refined.pred.bind(&env.lifted())),
        })),
        ITy::Con(con, args, range) => ITy::Con(
            *con,
            args.iter().map(|arg| bind_values(arg, env)).collect(),
            range.clone(),
        ),
        ITy::App(head, args) => ITy::App(
            *head,
            args.iter().map(|arg| bind_values(arg, env)).collect(),
        ),
        ITy::Fn(function) => {
            // 前の引数を参照する引数の型と、結果型・効果で環境の深さが違う。
            let mut current = env.clone();
            let mut params = Vec::with_capacity(function.params.len());
            for param in &function.params {
                params.push(bind_values(param, &current));
                current = current.lifted();
            }
            ITy::Fn(Box::new(IFnTy {
                contract: function.contract.clone(),
                params,
                ret: bind_values(&function.ret, &current),
                effect: IEffect {
                    failures: function
                        .effect
                        .failures
                        .iter()
                        .map(|failure| bind_values(failure, &current))
                        .collect(),
                    fixed: function.effect.fixed.clone(),
                    var: function.effect.var,
                },
            }))
        }
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => ty.clone(),
    }
}

/// 条件の型が解けるまで述語を決めない事実の節（設計書 01-12「Surface checking and acceptance with refinements」）。
///
/// 生成の時点では条件の型が型変数のことがある。値の文脈には仮の `Fact(True)` の節を
/// 置き、`finish_refine_obligations` が確定した条件の型から `branch_fact` の述語を作って
/// その節を置き換える。条件の型が Bool でない、又は篩を持たないときは `True` のまま
/// にする（前提に足しても受理を広げない）。
pub(super) struct PendingFact {
    /// 置き換える値の文脈の節の番号。
    pub(super) context: ValueCtxId,
    /// 生成の時点の条件の型（解く前の変数を含む）。
    pub(super) cond: ITy,
    /// 真の枝か偽の枝か。
    pub(super) value: bool,
    /// Lean の事実の列での置き方。真なら `Φ ++ [pred]`（if・`and`・`or` の
    /// 枝の事実）、偽なら `pred :: Φ`（guard の事実）。
    pub(super) append: bool,
    /// 比較の同値の層を極性で簡約するか（Lean の `openFact`）。if・`and`・`or` の
    /// 枝の事実と後ろの文へ渡す事実では簡約し、guard の事実（Lean の
    /// `pred.open true`）では簡約しない。
    pub(super) simplify: bool,
    /// 後ろの文へ渡す事実で、ほかに偽の枝の事実を連言に加える条件の型
    /// （`or` の各辺、`else if` の連なりの各条件。`push_exit_fact`）。
    /// 条件ごとに事実を作り、作れない条件（`True`）は連言から除く。
    pub(super) more: Vec<ITy>,
}

/// `if`・`else if`・`and`・`or`・guard の枝に、条件の型の事実の節を足す。
///
/// 返す番号は置いた節である。値の文脈の無い本体（標準ライブラリなど）には足さない。
/// 条件の型が Bool でない、又は篩を持たないときも、事実の節は作らない（Lean の
/// `branchFacts` は Bool の核でなければ `Φ` をそのまま返す）。
pub(super) fn push_branch_fact(
    ctx: &mut Body<'_, '_>,
    cond: &ITy,
    value: bool,
) -> Option<ValueCtxId> {
    push_branch_fact_kind(ctx, cond, value, true, true)
}

/// guard の事実（Lean の `pred.open true :: facts`。腕の事実の前に置く）。
pub(super) fn push_guard_fact(ctx: &mut Body<'_, '_>, cond: &ITy) -> Option<ValueCtxId> {
    push_branch_fact_kind(ctx, cond, true, false, false)
}

fn push_branch_fact_kind(
    ctx: &mut Body<'_, '_>,
    cond: &ITy,
    value: bool,
    append: bool,
    simplify: bool,
) -> Option<ValueCtxId> {
    ctx.value_context?;
    let context = ctx.push_value_context(ValueCtxEntry::Fact {
        pred: Pred::True,
        append,
    });
    ctx.pending_facts.push(PendingFact {
        context,
        cond: cond.clone(),
        value,
        append,
        simplify,
        more: Vec::new(),
    });
    Some(context)
}

/// 後ろの文へ渡す事実の節を足す。各条件の偽の枝の事実の連言である
/// （Lean の `E_IfOnlyFacts` の q。`or` の条件では両辺の偽の事実、`else if` の
/// 連なりでは各条件の偽の事実を、Lean の偽の枝の事実の列と同じ条件ごとに作る）。
pub(super) fn push_exit_conjunction(ctx: &mut Body<'_, '_>, conds: &[ITy]) -> Option<ValueCtxId> {
    let (first, rest) = conds.split_first()?;
    ctx.value_context?;
    let context = ctx.push_value_context(ValueCtxEntry::Fact {
        pred: Pred::True,
        append: true,
    });
    ctx.pending_facts.push(PendingFact {
        context,
        cond: first.clone(),
        value: false,
        append: true,
        simplify: true,
        more: rest.to_vec(),
    });
    Some(context)
}

/// Lean の `branchFacts`。条件の型が `{Bool | p}` のとき、全ての頂上の層の原子を
/// 内側から連言の原子へ分け、各原子を値 `value` で開いた述語を連言に組み直して返す。
/// 比較の同値の層は極性で簡約する（`open_fact`。Lean の `CheckStructural.openFact`）。
///
/// Bool でない核からは作らない。`guard` の事実は Lean の `inferArmsFuel` と同じく
/// 全原子の連言を真で開いた形のまま置くので、`simplify = false` で使う。
pub(super) fn branch_fact(cond: &ITy, value: bool, simplify: bool) -> Option<Pred> {
    let atoms = branch_atoms(cond)?;
    let opened: Vec<Pred> = atoms
        .iter()
        .map(|atom| {
            if simplify {
                open_fact(atom, value)
            } else {
                open_branch_atom(atom, value)
            }
        })
        .collect();
    if opened.is_empty() {
        return None;
    }
    Some(crate::types::refine::and_of_conjuncts(opened))
}

/// 頂上の層を値で開いた事実（Lean の `CheckStructural.openFact`）。比較の型付けの規則が
/// 付ける同値の層（`predicateIff (boolCond self true) P`）は、極性で簡約して真の枝の `P`、
/// 偽の枝の `P` の否定（`not Q` の否定は `Q`）にする。そのほかは `Pred.open` である。
pub(super) fn open_fact(atom: &Pred, value: bool) -> Pred {
    comparison_branch_atom(atom, value).unwrap_or_else(|| open_branch_atom(atom, value))
}

/// 否定（Lean の `CheckStructural.negateFact`）。`not Q` の否定は `Q` にする。
fn negate_fact(pred: Pred) -> Pred {
    if let Pred::Not(inner) = &pred {
        return inner.as_ref().clone();
    }
    Pred::Not(Box::new(pred))
}

/// 比較の結果の型の層 `predicateIff (boolCond self true) P` を極性で簡約する。
/// 真の枝の `P`、偽の枝の `P` の否定を返す。この形でなければ `None` である。
///
/// 形は Lean の `predicateIff` の定義（`or (and p q) (and (not p) (not q))`、
/// `p = boolCond (var 0) true`）に限る（Lean の `openFact` が照合する形）。
pub(super) fn comparison_branch_atom(atom: &Pred, value: bool) -> Option<Pred> {
    let Pred::Or(left, right) = atom else {
        return None;
    };
    let (Pred::And(left_cond, left_body), Pred::And(right_cond, right_body)) =
        (left.as_ref(), right.as_ref())
    else {
        return None;
    };
    if !is_bool_self_true(left_cond) {
        return None;
    }
    let Pred::Not(right_cond_inner) = right_cond.as_ref() else {
        return None;
    };
    if !is_bool_self_true(right_cond_inner) {
        return None;
    }
    let Pred::Not(right_body_inner) = right_body.as_ref() else {
        return None;
    };
    if right_body_inner.as_ref() != left_body.as_ref() {
        return None;
    }
    let opened = open_branch_atom(left_body, value);
    Some(if value { opened } else { negate_fact(opened) })
}

/// 自己が真であること（Lean の `boolCond (var 0) true`）。
fn is_bool_self_true(pred: &Pred) -> bool {
    matches!(
        pred,
        Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left: Term::Var(TermVar::Bound(0)),
            right: Term::Boolean(true),
        }
    )
}

/// 条件の型の頂上の篩の原子を、内側から順に返す。核が Bool でなければ `None`。
pub(super) fn branch_atoms(cond: &ITy) -> Option<Vec<Pred>> {
    if !boolean_core(cond) {
        return None;
    }
    let mut atoms = Vec::new();
    collect_bool_layers(cond, &mut atoms);
    Some(atoms)
}

/// 事実の原子を値 `value` で開く（Lean の `Pred.open`）。
pub(super) fn open_branch_atom(atom: &Pred, value: bool) -> Pred {
    // 番号 0 を値に置き換え、外の番号を一つ下げる。
    atom.bind(&ValueEnv {
        images: vec![Some(Term::Boolean(value))],
        shift_rest: 0,
    })
}

/// 型の核が Bool か（Lean の `rawTyEq t.core (.base .boolean)`）。
fn boolean_core(ty: &ITy) -> bool {
    match ty {
        ITy::Refined(refined) => boolean_core(&refined.base),
        ITy::Con(TyCon::Builtin(B::BOOLEAN), args, _) => args.is_empty(),
        ITy::Con(..)
        | ITy::Fn(_)
        | ITy::App(..)
        | ITy::Var(_)
        | ITy::Param(_)
        | ITy::Rigid { .. }
        | ITy::Error => false,
    }
}

/// 頂上の篩の層を内側から順に連言の原子へ分ける（Lean の `Ty.refinementPredicates`）。
fn collect_bool_layers(ty: &ITy, out: &mut Vec<Pred>) {
    let mut layers = Vec::new();
    let mut cursor = ty;
    while let ITy::Refined(refined) = cursor {
        layers.push(&refined.pred);
        cursor = &refined.base;
    }
    for pred in layers.into_iter().rev() {
        crate::types::refine::extend_conjuncts(out, pred);
    }
}

/// 呼び出しの結果型のスロット（Lean の `CheckOuterValues.Slot`）。
///
/// スロットの番号は `TermVar::ArgSlot` の `index`（署名の引数の位置）と同じである。
/// Lean の `slots` はソース順の位置 `j` を `n − j` に対応させるが、それは型の中の
/// 値の番号（`Bound`）を使うためであり、処理系は引数の値の項を `ArgSlot` で指すので、
/// 同じ引数を同じ `ArgSlot` の `index` で識別する（設計書 02-05「Closing call result types」）。
struct Slot {
    /// スロットの番号。`ArgSlot` の `index` と同じ。
    index: u32,
    /// 確定した引数の型の sort。sort を持たない型は `None`。
    sort: Option<Sort>,
    /// 所有元の data の構成子を宣言順のまま全件並べたもの。
    constructors: Vec<ConName>,
    /// 引数が値の式のときの、元の文脈での値の項。
    value: Option<Term>,
}

/// 呼び出しの結果型を外の文脈の型にする（Lean の `S.CheckOuterValues.outerTypeWithValues`、
/// 設計書 02-05「Closing call result types」）。
///
/// 頂上の各層を元の形のまま全スロットへ `retainableLayer` で判定し、満たさない層を
/// 丸ごと除く。残す層は `slot_terms` の像で一度だけ同時に置き換える。像は値の項
/// （局所・リテラル・引数の無い構成子）であり、`Bound` の番号を含まないので、
/// Lean の `n + 1` の持ち上げと外側の番号への戻しは要らない。
///
/// 頂上より内側の型・効果・依存の列が消えるスロットを読むなら、新しい置換をせずに
/// そのスロットの層を全て除く（Lean の `outerType` の候補は不正な自由スロットを
/// 残すので、受理扱いにしない。設計書 02-05「Closing call result types」）。
///
/// `slot_types` と `slot_terms` は署名の引数の順（`ArgSlot` の `index` と同じ順）に
/// 並べる。Lean の `slots` はソース順に並べるが、順序は `retainableLayer_perm` に
/// より結果に影響しない。
pub(super) fn close_call_result(
    call: NodeId,
    ty: &ITy,
    slot_types: &[ITy],
    slot_terms: &[Option<Term>],
    adts: &AdtTable,
) -> ITy {
    let count = slot_types.len().min(slot_terms.len());
    let mut slots = Vec::with_capacity(count);
    for (position, (slot_ty, value)) in slot_types.iter().zip(slot_terms).enumerate() {
        // 署名の位置が `u32` に収まらない型は、スロットの番号を決められないので閉じない。
        let Ok(index) = u32::try_from(position) else {
            return ty.clone();
        };
        let sort = slot_sort(slot_ty);
        let constructors = match sort {
            Some(Sort::Data) => slot_constructors(slot_ty, adts),
            None
            | Some(
                Sort::Integer
                | Sort::Character
                | Sort::Float64
                | Sort::Float32
                | Sort::Decimal
                | Sort::Boolean
                | Sort::Unit
                | Sort::String
                | Sort::List
                | Sort::Bytes
                | Sort::Map
                | Sort::Set
                | Sort::Target(_),
            ) => Vec::new(),
        };
        slots.push(Slot {
            index,
            sort,
            constructors,
            value: value.clone(),
        });
    }
    // 頂上だけでなく、入れ子の層も同じ規則で閉じる。値の引数を読む層は値の項で
    // 置き換え、値の無い引数（値の式でない引数）を読む層は丸ごと除く。外へ出す型に
    // 自由なスロットを残さない（設計書 02-05「Closing call result types」）。
    close_layers(ty, call, &slots)
}

/// 篩の層を、保持できる層だけ残して同時置換する。
///
/// 頂上の層は Lean の `closeLayers` と同じ規則で閉じる。入れ子の層も同じ規則で
/// 閉じ、値の項で置き換えられない層は除く。共変でない位置のスロットは、呼び出しの
/// 時点で断っているので、ここへは来ない。
fn close_layers(ty: &ITy, call: NodeId, slots: &[Slot]) -> ITy {
    match ty {
        ITy::Refined(refined) => {
            let base = close_layers(&refined.base, call, slots);
            if slots
                .iter()
                .all(|slot| retainable(slot, call, &refined.pred))
            {
                ITy::Refined(Box::new(IRefinedTy {
                    base,
                    binder: refined.binder.clone(),
                    pred: crate::types::refine::SharedPred::new(replace_slots(
                        call,
                        &refined.pred,
                        slots,
                    )),
                }))
            } else {
                // 条件を満たさない層は、連言の一部だけを残さず丸ごと除く。
                base
            }
        }
        ITy::Con(con, args, range) => ITy::Con(
            *con,
            args.iter()
                .map(|arg| close_layers(arg, call, slots))
                .collect(),
            range.clone(),
        ),
        ITy::App(head, args) => ITy::App(
            *head,
            args.iter()
                .map(|arg| close_layers(arg, call, slots))
                .collect(),
        ),
        ITy::Fn(function) => ITy::Fn(Box::new(IFnTy {
            contract: function.contract.clone(),
            params: function
                .params
                .iter()
                .map(|param| close_layers(param, call, slots))
                .collect(),
            ret: close_layers(&function.ret, call, slots),
            effect: IEffect {
                failures: function
                    .effect
                    .failures
                    .iter()
                    .map(|failure| close_layers(failure, call, slots))
                    .collect(),
                fixed: function.effect.fixed.clone(),
                var: function.effect.var,
            },
        })),
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => ty.clone(),
    }
}

/// 一つのスロットを元の層に移せるか（Lean の `Slot.retainable`）。
fn retainable(slot: &Slot, call: NodeId, pred: &Pred) -> bool {
    match (slot.sort.as_ref(), slot.value.as_ref()) {
        (Some(sort), Some(_)) if relation_enabled(slot.sort.as_ref(), &slot.constructors) => {
            retainable_at(sort, &slot.constructors, call, slot.index, pred)
        }
        _ => !pred_uses_slot_at(pred, call, slot.index),
    }
}

/// スロットの関係を作る sort か（Lean の `bindingRelationEnabled`）。
fn relation_enabled(sort: Option<&Sort>, constructors: &[ConName]) -> bool {
    match sort {
        None | Some(Sort::Target(_)) => false,
        Some(Sort::Data) => !constructors.is_empty(),
        Some(
            Sort::Integer
            | Sort::Character
            | Sort::Float64
            | Sort::Float32
            | Sort::Decimal
            | Sort::Boolean
            | Sort::Unit
            | Sort::String
            | Sort::List
            | Sort::Bytes
            | Sort::Map
            | Sort::Set,
        ) => true,
    }
}

/// 正規表現の記号の原子を、焦点のスロットを移せる位置だけで読むか
/// （Lean の `ValueSlot.regexAtomRetainable`）。
fn regex_compare_retainable(
    sort: &Sort,
    call: NodeId,
    index: u32,
    compared: &Sort,
    op: &Comparison,
    left: &Term,
    right: &Term,
) -> bool {
    if *compared != Sort::Boolean || *sort != Sort::String {
        return false;
    }
    let (application, form_ok) = match (left, right) {
        (application @ Term::App { .. }, Term::Boolean(value)) => (application, *value),
        (Term::Boolean(value), application @ Term::App { .. }) => (application, *value),
        _ => return false,
    };
    let form_ok = matches!(
        (op, form_ok),
        (Comparison::Eq, true) | (Comparison::Eq, false) | (Comparison::Ne, true)
    );
    if !form_ok {
        return false;
    }
    let Term::App { head, arguments } = application else {
        return false;
    };
    match (&head.symbol, arguments.as_slice()) {
        (SymbolRef::Builtin(LogicBuiltin::RegexMatch), [Some(text), Some(pattern)])
            if head.sig == regex_match_sig() =>
        {
            (direct_position(call, index, text) && !term_uses_slot_at(pattern, call, index))
                || (direct_position(call, index, pattern) && !term_uses_slot_at(text, call, index))
        }
        (SymbolRef::Builtin(LogicBuiltin::RegexPattern), [Some(pattern)])
            if head.sig == regex_pattern_sig() =>
        {
            direct_position(call, index, pattern)
        }
        _ => false,
    }
}

/// 一つの原子を、焦点のスロットを移せる位置だけを通って読む（Lean の
/// `ValueSlot.retainableAt`）。
fn retainable_at(
    sort: &Sort,
    constructors: &[ConName],
    call: NodeId,
    index: u32,
    pred: &Pred,
) -> bool {
    if !pred_uses_slot_at(pred, call, index) {
        return true;
    }
    match pred {
        Pred::Eq(left, right) | Pred::Le(left, right) | Pred::Lt(left, right) => {
            integer_position(sort, call, index, left) && integer_position(sort, call, index, right)
        }
        Pred::Compare {
            sort: compared,
            op,
            left,
            right,
        } => {
            regex_compare_retainable(sort, call, index, compared, op, left, right)
                || (compared == sort
                    && scalar(sort)
                    && direct_position(call, index, left)
                    && direct_position(call, index, right))
        }
        Pred::CharactersIn { text, .. } => {
            *sort == Sort::String && direct_position(call, index, text)
        }
        Pred::FloatClass { width, value, .. } => {
            float_sort(width) == *sort && direct_position(call, index, value)
        }
        Pred::ConstructorIs { value, constructor } => {
            *sort == Sort::Data
                && constructors.contains(constructor)
                && data_position(call, index, value)
        }
        // Lean の `retainableAt` の `obsEq r a b`: data は焦点も述語も data の sort の
        // ときに data の位置で残し、list は焦点も述語も list の sort のときに直接の位置で残す。
        Pred::ObsEq(observed, left, right) => {
            (*sort == Sort::Data
                && *observed == Sort::Data
                && data_position(call, index, left)
                && data_position(call, index, right))
                || (*sort == Sort::List
                    && *observed == Sort::List
                    && direct_position(call, index, left)
                    && direct_position(call, index, right))
        }
        Pred::And(left, right) | Pred::Or(left, right) => {
            retainable_at(sort, constructors, call, index, left)
                && retainable_at(sort, constructors, call, index, right)
        }
        Pred::Not(argument) => retainable_at(sort, constructors, call, index, argument),
        Pred::True | Pred::False | Pred::DecimalRepresented(_) | Pred::Member { .. } => false,
    }
}

/// 焦点のスロットを整数の位置で読むか（Lean の `ValueSlot.integerPosition`）。
fn integer_position(sort: &Sort, call: NodeId, index: u32, term: &Term) -> bool {
    if !term_uses_slot_at(term, call, index) {
        return true;
    }
    match term {
        Term::Var(TermVar::ArgSlot {
            call: other,
            index: other_index,
        }) => *other == call && *other_index == index && *sort == Sort::Integer,
        Term::Measure(measure, inner) => {
            matches!(
                &**inner,
                Term::Var(TermVar::ArgSlot { call: other, index: other_index })
                    if *other == call && *other_index == index
            ) && measured(sort, measure)
        }
        Term::Add(left, right) => {
            integer_position(sort, call, index, left) && integer_position(sort, call, index, right)
        }
        Term::Neg(inner) | Term::Scale(_, inner) => integer_position(sort, call, index, inner),
        Term::Field(..) => {
            *sort == Sort::Data && chain_result(call, index, term) == Some(Sort::Integer)
        }
        Term::App { head, arguments } => match (&head.symbol, &head.sig, arguments.as_slice()) {
            (
                SymbolRef::Builtin(LogicBuiltin::IntDiv | LogicBuiltin::IntMod),
                sig,
                [Some(left), Some(right)],
            ) if *sig == logic_sig() => {
                integer_position(sort, call, index, left)
                    && integer_position(sort, call, index, right)
            }
            _ => false,
        },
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
        | Term::TargetValue(_) => false,
    }
}

/// 焦点のスロットを直接の変数としてだけ読む位置か（Lean の `directPosition`）。
fn direct_position(call: NodeId, index: u32, term: &Term) -> bool {
    if !term_uses_slot_at(term, call, index) {
        return true;
    }
    matches!(
        term,
        Term::Var(TermVar::ArgSlot { call: other, index: other_index })
            if *other == call && *other_index == index
    )
}

/// 焦点のスロットを根とする欄の射影の列の、最終結果の sort（Lean の `ValueSlot.chainResult`）。
fn chain_result(call: NodeId, index: u32, term: &Term) -> Option<Sort> {
    match term {
        Term::Var(TermVar::ArgSlot {
            call: other,
            index: other_index,
        }) if *other == call && *other_index == index => Some(Sort::Data),
        Term::Field(field, inner) => match chain_result(call, index, inner) {
            Some(Sort::Data) => Some(field.result.clone()),
            _ => None,
        },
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
        | Term::Add(..)
        | Term::Neg(_)
        | Term::Scale(..)
        | Term::App { .. } => None,
    }
}

/// 焦点のスロットを、直接か欄の射影の列を通してだけ読む位置か（Lean の `ValueSlot.dataPosition`）。
fn data_position(call: NodeId, index: u32, term: &Term) -> bool {
    !term_uses_slot_at(term, call, index) || chain_result(call, index, term) == Some(Sort::Data)
}

/// 測度がその sort の入力を取るか（Lean の `ValueSlot.measured`）。
fn measured(sort: &Sort, measure: &Measure) -> bool {
    matches!(
        (sort, measure),
        (Sort::Character, Measure::CharacterCode)
            | (Sort::String, Measure::StringBytes)
            | (Sort::String, Measure::StringCharacters)
            | (Sort::List, Measure::ListLength)
            | (Sort::Bytes, Measure::BytesLength)
            | (Sort::Map, Measure::MapSize)
            | (Sort::Set, Measure::SetSize)
    )
}

/// 比較の等号を持つ sort か（Lean の `FieldRelation.Scalar`）。
fn scalar(sort: &Sort) -> bool {
    matches!(
        sort,
        Sort::Character
            | Sort::Decimal
            | Sort::Float64
            | Sort::Float32
            | Sort::Boolean
            | Sort::String
            | Sort::Unit
    )
}

/// 浮動小数点数の幅に対応する sort。
fn float_sort(width: &FloatWidth) -> Sort {
    match width {
        FloatWidth::Binary32 => Sort::Float32,
        FloatWidth::Binary64 => Sort::Float64,
    }
}

/// 残す層のスロットを、元の層に対して一度だけ同時に置き換える（Lean の
/// `replaceLayer`）。像へ置換を再び当てない。
fn replace_slots(call: NodeId, pred: &Pred, slots: &[Slot]) -> Pred {
    match pred {
        Pred::True => Pred::True,
        Pred::False => Pred::False,
        Pred::Eq(left, right) => Pred::Eq(
            replace_slot_term(call, left, slots),
            replace_slot_term(call, right, slots),
        ),
        Pred::ObsEq(sort, left, right) => Pred::ObsEq(
            sort.clone(),
            replace_slot_term(call, left, slots),
            replace_slot_term(call, right, slots),
        ),
        Pred::Le(left, right) => Pred::Le(
            replace_slot_term(call, left, slots),
            replace_slot_term(call, right, slots),
        ),
        Pred::Lt(left, right) => Pred::Lt(
            replace_slot_term(call, left, slots),
            replace_slot_term(call, right, slots),
        ),
        Pred::Compare {
            sort,
            op,
            left,
            right,
        } => Pred::Compare {
            sort: sort.clone(),
            op: op.clone(),
            left: replace_slot_term(call, left, slots),
            right: replace_slot_term(call, right, slots),
        },
        Pred::FloatClass {
            width,
            class,
            value,
        } => Pred::FloatClass {
            width: width.clone(),
            class: class.clone(),
            value: replace_slot_term(call, value, slots),
        },
        Pred::DecimalRepresented(value) => {
            Pred::DecimalRepresented(replace_slot_term(call, value, slots))
        }
        Pred::CharactersIn { text, lo, hi } => Pred::CharactersIn {
            text: replace_slot_term(call, text, slots),
            lo: *lo,
            hi: *hi,
        },
        Pred::Member { kind, value, range } => Pred::Member {
            kind: *kind,
            value: replace_slot_term(call, value, slots),
            range: range.clone(),
        },
        Pred::ConstructorIs { value, constructor } => Pred::ConstructorIs {
            value: replace_slot_term(call, value, slots),
            constructor: constructor.clone(),
        },
        Pred::And(left, right) => Pred::And(
            Box::new(replace_slots(call, left, slots)),
            Box::new(replace_slots(call, right, slots)),
        ),
        Pred::Or(left, right) => Pred::Or(
            Box::new(replace_slots(call, left, slots)),
            Box::new(replace_slots(call, right, slots)),
        ),
        Pred::Not(argument) => Pred::Not(Box::new(replace_slots(call, argument, slots))),
    }
}

/// 一つの項のスロットを像へ置き換える（Lean の `simultaneousImage`）。
fn replace_slot_term(call: NodeId, term: &Term, slots: &[Slot]) -> Term {
    if let Term::Var(TermVar::ArgSlot { call: other, index }) = term
        && *other == call
        && let Ok(position) = usize::try_from(*index)
        && let Some(slot) = slots.get(position)
        && relation_enabled(slot.sort.as_ref(), &slot.constructors)
        && let Some(value) = &slot.value
    {
        return value.clone();
    }
    match term {
        Term::Var(_)
        | Term::Integer(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::BytesValue(_)
        | Term::TargetValue(_) => term.clone(),
        Term::ListValue(items) => Term::ListValue(
            items
                .iter()
                .map(|item| {
                    item.as_ref()
                        .map(|item| replace_slot_term(call, item, slots))
                })
                .collect(),
        ),
        Term::SetValue(items) => Term::SetValue(
            items
                .iter()
                .map(|item| {
                    item.as_ref()
                        .map(|item| replace_slot_term(call, item, slots))
                })
                .collect(),
        ),
        Term::App { head, arguments } => Term::App {
            head: head.clone(),
            arguments: arguments
                .iter()
                .map(|item| {
                    item.as_ref()
                        .map(|item| replace_slot_term(call, item, slots))
                })
                .collect(),
        },
        Term::MapValue { keys, values } => Term::MapValue {
            keys: keys
                .iter()
                .map(|key| key.as_ref().map(|key| replace_slot_term(call, key, slots)))
                .collect(),
            values: values
                .iter()
                .map(|value| {
                    value
                        .as_ref()
                        .map(|value| replace_slot_term(call, value, slots))
                })
                .collect(),
        },
        Term::DataValue {
            constructor,
            fields,
        } => Term::DataValue {
            constructor: constructor.clone(),
            fields: fields
                .iter()
                .map(|field| {
                    field
                        .as_ref()
                        .map(|field| replace_slot_term(call, field, slots))
                })
                .collect(),
        },
        Term::Field(reference, inner) => Term::Field(
            reference.clone(),
            Box::new(replace_slot_term(call, inner, slots)),
        ),
        Term::Measure(measure, inner) => Term::Measure(
            measure.clone(),
            Box::new(replace_slot_term(call, inner, slots)),
        ),
        Term::Add(left, right) => Term::Add(
            Box::new(replace_slot_term(call, left, slots)),
            Box::new(replace_slot_term(call, right, slots)),
        ),
        Term::Neg(inner) => Term::Neg(Box::new(replace_slot_term(call, inner, slots))),
        Term::Scale(coefficient, inner) => Term::Scale(
            *coefficient,
            Box::new(replace_slot_term(call, inner, slots)),
        ),
    }
}

/// スロットの型の sort（Lean の `Ty.sort?`）。
pub(super) fn slot_sort(ty: &ITy) -> Option<Sort> {
    match ty {
        ITy::Refined(refined) => slot_sort(&refined.base),
        ITy::Con(TyCon::Adt(_), _, _) => Some(Sort::Data),
        // 組み込みの sort の表は `decls` の一つを使う。引数は sort に影響しない。
        ITy::Con(con, _, _) => {
            super::decls::sort_of_ty(&Ty::Con(*con, Vec::new(), RangeIndex::TOP))
        }
        ITy::Fn(_)
        | ITy::App(..)
        | ITy::Var(_)
        | ITy::Param(_)
        | ITy::Rigid { .. }
        | ITy::Error => None,
    }
}

/// スロットの型の芯が data なら、所有元の構成子を宣言順のまま全件返す
/// （Lean の `D.dataConstructors`）。
fn slot_constructors(ty: &ITy, adts: &AdtTable) -> Vec<ConName> {
    let mut core = ty;
    while let ITy::Refined(refined) = core {
        core = &refined.base;
    }
    let ITy::Con(TyCon::Adt(data), _, _) = core else {
        return Vec::new();
    };
    adts.get(*data)
        .map(|definition| {
            definition
                .ctors
                .iter()
                .map(|constructor| ConName::declared(constructor.binding))
                .collect()
        })
        .unwrap_or_default()
}

/// 述語が特定のスロットを読むか（Lean の `ValueSlot.predFree` の否定）。
fn pred_uses_slot_at(pred: &Pred, call: NodeId, index: u32) -> bool {
    let mut conjuncts = Vec::new();
    crate::types::refine::extend_conjuncts(&mut conjuncts, pred);
    conjuncts
        .iter()
        .any(|conjunct| pred_atom_uses_slot_at(conjunct, call, index))
}

/// 連言を開いた後の一つの原子（`Or`・`Not` はそのまま）が、そのスロットを読むか。
fn pred_atom_uses_slot_at(pred: &Pred, call: NodeId, index: u32) -> bool {
    match pred {
        Pred::True | Pred::False => false,
        Pred::Eq(left, right)
        | Pred::Le(left, right)
        | Pred::Lt(left, right)
        | Pred::ObsEq(_, left, right) => {
            term_uses_slot_at(left, call, index) || term_uses_slot_at(right, call, index)
        }
        Pred::Compare { left, right, .. } => {
            term_uses_slot_at(left, call, index) || term_uses_slot_at(right, call, index)
        }
        Pred::FloatClass { value, .. }
        | Pred::DecimalRepresented(value)
        | Pred::CharactersIn { text: value, .. }
        | Pred::Member { value, .. }
        | Pred::ConstructorIs { value, .. } => term_uses_slot_at(value, call, index),
        Pred::And(left, right) | Pred::Or(left, right) => {
            pred_atom_uses_slot_at(left, call, index) || pred_atom_uses_slot_at(right, call, index)
        }
        Pred::Not(argument) => pred_atom_uses_slot_at(argument, call, index),
    }
}

/// 項がそのスロットを読むか。
fn term_uses_slot_at(term: &Term, call: NodeId, index: u32) -> bool {
    match term {
        Term::Var(TermVar::ArgSlot {
            call: other,
            index: other_index,
        }) => *other == call && *other_index == index,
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
        | Term::Field(_, _)
        | Term::Measure(_, _)
        | Term::Add(_, _)
        | Term::Neg(_)
        | Term::Scale(_, _)
        | Term::App { .. } => term_uses_slot_at_children(term, call, index),
    }
}

/// 子のどれかがそのスロットを読むか。
fn term_uses_slot_at_children(term: &Term, call: NodeId, index: u32) -> bool {
    match term {
        Term::Var(_)
        | Term::Integer(_)
        | Term::Character(_)
        | Term::Float64(_)
        | Term::Float32(_)
        | Term::Decimal { .. }
        | Term::Boolean(_)
        | Term::Unit
        | Term::String(_)
        | Term::BytesValue(_)
        | Term::TargetValue(_) => false,
        Term::ListValue(items)
        | Term::SetValue(items)
        | Term::App {
            arguments: items, ..
        } => items
            .iter()
            .flatten()
            .any(|item| term_uses_slot_at(item, call, index)),
        Term::MapValue { keys, values } => keys
            .iter()
            .chain(values)
            .flatten()
            .any(|item| term_uses_slot_at(item, call, index)),
        Term::DataValue { fields, .. } => fields
            .iter()
            .flatten()
            .any(|field| term_uses_slot_at(field, call, index)),
        Term::Field(_, inner) | Term::Measure(_, inner) | Term::Neg(inner) => {
            term_uses_slot_at(inner, call, index)
        }
        Term::Add(left, right) => {
            term_uses_slot_at(left, call, index) || term_uses_slot_at(right, call, index)
        }
        Term::Scale(_, inner) => term_uses_slot_at(inner, call, index),
    }
}

/// 合流の型（Lean の `joinType`、設計書 02-05「Joining types with refinements」）。
///
/// 二つの出どころ a・b について、a ≤ b が判定の手続きで `Proved` なら b、次に
/// b ≤ a が `Proved` なら a、どちらでもなく篩を除いた核（core）が構造で等しければ
/// 篩を除いた a の核を返す。三つ以上の出どころは書いた順に二つずつ畳む。
/// 失敗した含意を新しい篩の根拠にしない（`Proved` だけを受理に使う）。
///
/// 含意の文脈は、`JoinRecord` が持つ合流の位置の値の文脈を確定した型で `OutCtx` へ
/// 写して作る。写せない（型が未確定・文脈が欠ける）とき、予算を使い切ったとき、
/// `Proved` でないときは、その方向の含意を失敗として次へ進む（受理を広げない側。
/// 処理系の不具合にしない。設計書 02-05「Joining types with refinements」）。
pub(super) fn join_type(
    solver: &Solver,
    ctx: &Body<'_, '_>,
    record: &JoinRecord,
    limit: Option<StepLimit>,
) -> Option<ITy> {
    let first = record.sources.first()?;
    if let Some(node) = record.guide_node
        && let Some(fixed) = ctx.fixed_joins.get(&node)
    {
        return Some(fixed.clone());
    }
    let context = first.ctx;
    let reason = first.reason.clone();
    let mut joined = first.ty.clone();
    for source in record.sources.iter().skip(1) {
        joined = join_pair(solver, ctx, &joined, &source.ty, context, &reason, limit)?;
    }
    Some(joined)
}

/// 候補の述語を全ての出どころで示せた連言を、結合の型にする。
pub(super) fn candidate_join_type(
    ctx: &mut Body<'_, '_>,
    record: &JoinRecord,
    limit: StepLimit,
    chosen: &std::collections::HashMap<u32, ITy>,
    recorder: &mut super::refine_check::ConditionRecorder,
) -> Option<ITy> {
    let Some(node) = record.guide_node else {
        ctx.diagnostics
            .push(crate::diag::internal::internal_diagnostic(
                "check",
                "candidate join has no guide node",
                None,
                crate::diag::internal::FaultThread::Stage,
            ));
        return None;
    };
    let Some(flow) = ctx.candidate_flow.as_deref() else {
        ctx.diagnostics
            .push(crate::diag::internal::internal_diagnostic(
                "check",
                "candidate join has no flow graph",
                None,
                crate::diag::internal::FaultThread::Stage,
            ));
        return None;
    };
    let related = flow.related(&[super::candidate_flow::FlowNode::Expr(node)]);
    let solver = &ctx.solver;
    let returning: Vec<&super::context::JoinSource> = record
        .sources
        .iter()
        .filter(|source| !source.never_returns)
        .collect();
    let first = *returning.first()?;
    let resolve_source = |source: &super::context::JoinSource| -> ITy {
        if let ITy::Var(var) = &source.ty
            && let Some(candidate) = chosen.get(&var.0)
        {
            return solver.zonk(candidate);
        }
        solver.zonk(&source.ty)
    };
    let first_ty = resolve_source(first);
    let core = super::generate::erase_refinements(&first_ty).unwrap_or_else(|| first_ty.clone());
    if solver.unresolved_type(&core) || solver.contains_error(&core) || core.has_refinement() {
        return None;
    }
    for source in returning.iter().skip(1) {
        let ty = resolve_source(source);
        let source_core = super::generate::erase_refinements(&ty).unwrap_or(ty);
        if source_core != core {
            return None;
        }
    }
    let local_sorts = ctx.guide_local_sorts(Some(first.ctx));
    let mut remaining = limit;
    let mut accepted = Vec::new();
    let mut binder = None;
    for candidate in &ctx.join_candidates {
        if remaining.value == 0 {
            break;
        }
        if !candidate
            .origins
            .iter()
            .any(|origin| related.contains(origin))
        {
            continue;
        }
        let ITy::Refined(refined) = &candidate.ty else {
            continue;
        };
        let base = solver.zonk(&refined.base);
        if base != core
            || !guide_type_supported(&refined.base)
            || !candidate_formation_ok(ctx, solver, refined, &core, &local_sorts)
        {
            continue;
        }
        let mut candidate_ok = true;
        for (index, source) in returning.iter().enumerate() {
            let source_ty = resolve_source(source);
            let (ok, used) = candidate_implied(
                solver,
                ctx,
                CandidateObligation {
                    from: &source_ty,
                    to: &candidate.ty,
                    context: source.branch_ctx,
                    value: source.value.as_ref(),
                    reason: &source.reason,
                },
                remaining,
                recorder,
            );
            remaining.value = remaining.value.saturating_sub(used);
            if !ok {
                candidate_ok = false;
                break;
            }
            if remaining.value == 0 && returning.len().saturating_sub(index) > 1 {
                candidate_ok = false;
                break;
            }
        }
        if candidate_ok {
            binder.get_or_insert_with(|| refined.binder.clone());
            accepted.push((*refined.pred).clone());
            if remaining.value == 0 {
                break;
            }
        }
    }
    let binder = binder?;
    let pred = crate::types::refine::and_of_conjuncts(accepted);
    Some(ITy::Refined(Box::new(IRefinedTy {
        base: core,
        binder,
        pred: crate::types::refine::SharedPred::new(pred),
    })))
}

/// Lean の `CheckInput.guideTypeSupported` に当たる判定。効果の行を持つ型を候補にしない。
pub(super) fn guide_type_supported(ty: &ITy) -> bool {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            ITy::Fn(_) => return false,
            ITy::Refined(refined) => pending.push(&refined.base),
            ITy::Con(_, args, _) | ITy::App(_, args) => pending.extend(args),
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
        }
    }
    true
}

struct GuideSortCtx {
    self_sort: Sort,
    locals: std::collections::HashMap<BindingId, Sort>,
}

impl SortCtx for GuideSortCtx {
    fn bound(&self, index: u32) -> Option<Sort> {
        (index == 0).then(|| self.self_sort.clone())
    }

    fn local(&self, id: BindingId) -> Option<Sort> {
        self.locals.get(&id).cloned()
    }
}

/// 案内の型が Lean の `CheckFormation.annotation` を満たすかを、sort と宣言済みの記号で確かめる。
pub(super) fn candidate_formation_ok(
    ctx: &Body<'_, '_>,
    solver: &Solver,
    refined: &IRefinedTy,
    core: &ITy,
    locals: &std::collections::HashMap<BindingId, Sort>,
) -> bool {
    let core = solver.finalize(core, ctx.decls.resolved);
    guide_type_supported(&refined.base)
        && guide_formation_ok(&ctx.decls.out.adts, &core, refined, locals)
}

/// 行き先の閉じた篩型から作る案内。参照する局所は、位置の値の文脈で見える
/// sort 付きの局所に限る。`Bound(1)` 以上と `ArgSlot` は sort を引けず落ちる。
pub(super) fn auto_guide_formation_ok(
    adts: &AdtTable,
    base: &Ty,
    refined: &IRefinedTy,
    locals: &std::collections::HashMap<BindingId, Sort>,
) -> bool {
    guide_type_supported(&refined.base) && guide_formation_ok(adts, base, refined, locals)
}

fn guide_formation_ok(
    adts: &AdtTable,
    base: &Ty,
    refined: &IRefinedTy,
    locals: &std::collections::HashMap<BindingId, Sort>,
) -> bool {
    let Some(self_sort) = super::decls::sort_of_ty(base) else {
        return false;
    };
    refined
        .pred
        .check_sorts(&GuideSortCtx {
            self_sort,
            locals: locals.clone(),
        })
        .is_ok()
        && guide_pred_declared(adts, &refined.pred)
}

fn guide_pred_declared(adts: &AdtTable, pred: &Pred) -> bool {
    let mut preds = vec![pred];
    let mut terms = Vec::new();
    while let Some(pred) = preds.pop() {
        match pred {
            Pred::True | Pred::False => {}
            Pred::Eq(left, right)
            | Pred::Le(left, right)
            | Pred::Lt(left, right)
            | Pred::ObsEq(_, left, right) => {
                terms.push(left);
                terms.push(right);
            }
            Pred::Compare { left, right, .. } => {
                terms.push(left);
                terms.push(right);
            }
            Pred::FloatClass { value, .. }
            | Pred::DecimalRepresented(value)
            | Pred::CharactersIn { text: value, .. }
            | Pred::Member { value, .. }
            | Pred::ConstructorIs { value, .. } => terms.push(value),
            Pred::And(left, right) | Pred::Or(left, right) => {
                preds.push(left);
                preds.push(right);
            }
            Pred::Not(argument) => preds.push(argument),
        }
    }
    while let Some(term) = terms.pop() {
        match term {
            Term::Field(reference, receiver) => {
                if !field_ref_declared(adts, reference) {
                    return false;
                }
                terms.push(receiver);
            }
            Term::DataValue {
                constructor,
                fields,
            } => {
                let Some(binding) = constructor.binding() else {
                    return false;
                };
                let mut found = false;
                for (_, adt) in adts.adts.iter() {
                    if let Some(ctor) = adt.ctors.iter().find(|ctor| ctor.binding == binding) {
                        if ctor.fields.len() != fields.len() {
                            return false;
                        }
                        found = true;
                        break;
                    }
                }
                if !found {
                    return false;
                }
                terms.extend(fields.iter().flatten());
            }
            Term::ListValue(items) | Term::SetValue(items) => {
                terms.extend(items.iter().flatten());
            }
            Term::MapValue { keys, values } => {
                terms.extend(keys.iter().flatten());
                terms.extend(values.iter().flatten());
            }
            Term::App { arguments, .. } => {
                terms.extend(arguments.iter().flatten());
            }
            Term::Measure(_, argument) | Term::Neg(argument) | Term::Scale(_, argument) => {
                terms.push(argument)
            }
            Term::Add(left, right) => {
                terms.push(left);
                terms.push(right);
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
            | Term::BytesValue(_)
            | Term::TargetValue(_) => {}
        }
    }
    true
}

fn field_ref_declared(adts: &AdtTable, reference: &FieldRef) -> bool {
    let Some(adt) = adts.get(reference.owner) else {
        return false;
    };
    let Some(ctor) = adt
        .ctors
        .iter()
        .find(|ctor| ctor.binding == reference.constructor)
    else {
        return false;
    };
    let Some(field) = ctor
        .fields
        .get(usize::try_from(reference.position).unwrap_or(usize::MAX))
    else {
        return false;
    };
    super::decls::sort_of_ty(field) == Some(reference.result.clone())
}

/// 候補の型 `to` を、枝の文脈と値の候補を使って判定する。打ち切りも候補の棄却として扱う。
struct CandidateObligation<'a> {
    from: &'a ITy,
    to: &'a ITy,
    context: ValueCtxId,
    value: Option<&'a super::refine_value::ValueCandidate>,
    reason: &'a Reason,
}

fn candidate_implied(
    solver: &Solver,
    ctx: &Body<'_, '_>,
    obligation: CandidateObligation<'_>,
    limit: StepLimit,
    recorder: &mut super::refine_check::ConditionRecorder,
) -> (bool, u64) {
    let CandidateObligation {
        from,
        to,
        context,
        value,
        reason,
    } = obligation;
    if solver.unresolved_type(from)
        || solver.unresolved_type(to)
        || solver.contains_error(from)
        || solver.contains_error(to)
    {
        return (false, 0);
    }
    let (Some(from), Some(to)) = (
        solver.finalize_valid(from, ctx.decls.resolved),
        solver.finalize_valid(to, ctx.decls.resolved),
    ) else {
        return (false, 0);
    };
    let value = value.and_then(|candidate| super::refine_value::value_term(candidate, &from));
    let Some(entries) = super::context::obligation_context_with(
        &ctx.value_context_chain_refs(context),
        solver,
        ctx.decls.resolved,
        &from,
        &to,
        value.as_ref(),
    ) else {
        return (false, 0);
    };
    let Some(ctx_entries) =
        super::context::out_context_entries(entries, solver, ctx.decls.resolved)
    else {
        return (false, 0);
    };
    let Some(def) = ctx.refine_owner() else {
        return (false, 0);
    };
    let outcome = super::RefineOutcome {
        def,
        from,
        to,
        reason: reason.clone(),
        ctx: ctx_entries,
        value,
    };
    recorder.begin_attempt(&outcome, &[], &std::collections::HashSet::new());
    let (verdict, _) = super::refine_check::check_outcome_recorded(
        &outcome,
        &ctx.decls.out.data_variances,
        &ctx.decls.out.adts,
        limit,
        super::ConditionAttempt::Full,
        recorder,
    );
    let accepted = matches!(verdict, super::refine_check::RefineVerdict::Accepted { .. });
    let used = match verdict {
        super::refine_check::RefineVerdict::Accepted { usage } => usage
            .iter()
            .map(|usage| usage.used)
            .fold(0u64, u64::saturating_add),
        super::refine_check::RefineVerdict::NotProved { outcome, .. } => outcome.usage.used,
        super::refine_check::RefineVerdict::Mismatch(_)
        | super::refine_check::RefineVerdict::QueryFailed(_) => 0,
    };
    (accepted, used.min(limit.value))
}

/// 明示の要素型を書き出すリストに限り、値との関係を含意の証拠に使う。
/// 選ぶ型は元の要素型であり、証拠のための単一の値の型を要素型へ強めない
/// （Lean の `.list t es` と `ValsTys`、設計書 02-05「Joining types with refinements」）。
pub(super) fn join_list_type(
    solver: &Solver,
    ctx: &Body<'_, '_>,
    record: &JoinRecord,
    limit: Option<StepLimit>,
) -> Option<ITy> {
    let first = record.sources.first()?;
    let mut joined = solver.zonk(&first.ty);
    let mut candidate = first.value.as_ref();
    for source in record.sources.iter().skip(1) {
        let right = solver.zonk(&source.ty);
        if joined == right {
            candidate = None;
            continue;
        }
        let related = |ty: &ITy, candidate: Option<&super::refine_value::ValueCandidate>| {
            // 本体のない制約検査には関係を足さない。本体の上限値は含意の問い合わせだけに使う。
            if limit.is_none() {
                return ty.clone();
            }
            let ty_out = solver.finalize(ty, ctx.decls.resolved);
            candidate
                .and_then(|value| super::refine_value::value_term(value, &ty_out))
                .and_then(|term| ctx.relation_type(&ty_out, &term, FIELD_RELATION_BUILD_LIMIT))
                .map(|(_, related)| related)
                .unwrap_or_else(|| ty.clone())
        };
        let left_related = related(&joined, candidate);
        let right_related = related(&right, source.value.as_ref());
        let result = join_pair(
            solver,
            ctx,
            &left_related,
            &right_related,
            first.ctx,
            &first.reason,
            limit,
        )?;
        joined = if result == right_related {
            right
        } else if result == left_related {
            joined
        } else {
            result
        };
        candidate = None;
    }
    Some(joined)
}

/// 二つの型の合流。`join_type` の一歩。
fn join_pair(
    solver: &Solver,
    ctx: &Body<'_, '_>,
    left: &ITy,
    right: &ITy,
    context: ValueCtxId,
    reason: &Reason,
    limit: Option<StepLimit>,
) -> Option<ITy> {
    let left = solver.zonk(left);
    let right = solver.zonk(right);
    // 同じ型どうしの合流は、証明の問い合わせをせずにその型にする。同じ篩を
    // 持つリストの要素型を、証明の失敗で基の型へ戻さない。
    if left == right {
        return Some(left);
    }
    if let Some(limit) = limit {
        // 篩型と、その篩を外した核と同じ篩の無い型の向きは、頂上の篩を忘れるだけで
        // 成り立つ（Lean の `leFuel` の `.refined x p, b` の腕は論理の証明を要しない）。
        // この向きは問い合わせをしない。逆の向き（篩の無い型 → 篩型）は従来どおり
        // 問い合わせ、成り立てば篩型を選ぶ（Lean の `joinType` と同じ順と結果）。
        if forgets_to(solver, &left, &right)
            || implied(solver, ctx, &left, &right, context, reason, limit)
        {
            return Some(right);
        }
        if forgets_to(solver, &right, &left)
            || implied(solver, ctx, &right, &left, context, reason, limit)
        {
            return Some(left);
        }
    }
    // 両方向が失敗したら、篩を除いた核が範囲を含めて構造で等しいときだけ核へ
    // 忘却する。核が合わないとき（範囲の違う固定の型など）は合流の型を決めず、
    // 解く段の後戻りの比較に任せる（設計書 02-05「Joining types with refinements」）。
    let left_core = super::generate::erase_refinements(&left).unwrap_or_else(|| left.clone());
    let right_core = super::generate::erase_refinements(&right).unwrap_or_else(|| right.clone());
    if left_core == right_core
        && !solver.unresolved_type(&left_core)
        && !solver.contains_error(&left_core)
    {
        return Some(left_core);
    }
    None
}

/// `from` が篩型で、その篩を全て外した核が、篩を持たない `to` と範囲の添字まで含めて
/// 構造で等しいか。このとき `from ≤ to` は頂上の篩を忘れるだけで成り立つ。
/// `to` が未確定か誤りを含むときは偽にする（`implied` が問い合わせの前に偽を返す場合）。
fn forgets_to(solver: &Solver, from: &ITy, to: &ITy) -> bool {
    let ITy::Refined(_) = from else {
        return false;
    };
    let mut base = from;
    while let ITy::Refined(refined) = base {
        base = &refined.base;
    }
    !to.has_refinement()
        && !base.has_refinement()
        && base == to
        && !solver.unresolved_type(to)
        && !solver.contains_error(to)
}

/// 合流の一方向の含意 `from ≤ to` が判定の手続きで `Proved` か。
fn implied(
    solver: &Solver,
    ctx: &Body<'_, '_>,
    from: &ITy,
    to: &ITy,
    context: ValueCtxId,
    reason: &Reason,
    limit: StepLimit,
) -> bool {
    if solver.unresolved_type(from)
        || solver.unresolved_type(to)
        || solver.contains_error(from)
        || solver.contains_error(to)
    {
        return false;
    }
    let (Some(from), Some(to)) = (
        solver.finalize_valid(from, ctx.decls.resolved),
        solver.finalize_valid(to, ctx.decls.resolved),
    ) else {
        return false;
    };
    let Some(entries) = super::context::obligation_context_with(
        &ctx.value_context_chain_refs(context),
        solver,
        ctx.decls.resolved,
        &from,
        &to,
        None,
    ) else {
        return false;
    };
    let Some(ctx_entries) =
        super::context::out_context_entries(entries, solver, ctx.decls.resolved)
    else {
        return false;
    };
    let Some(def) = ctx.refine_owner() else {
        return false;
    };
    let outcome = super::RefineOutcome {
        def,
        from,
        to,
        reason: reason.clone(),
        ctx: ctx_entries,
        value: None,
    };
    matches!(
        super::refine_check::check_outcome_with_declarations(
            &outcome,
            &ctx.decls.out.data_variances,
            &ctx.decls.out.adts,
            limit,
        ),
        super::refine_check::RefineVerdict::Accepted { .. }
    )
}

/// match の腕の事実を、解いた後の型から作るための材料（Lean の `HasArmsQ`）。
///
/// 生成の時点では照合する値の型とパターンの束縛の型が型変数のことがある。
/// `finish_refine_obligations` が確定した型から `pathFacts`・`fieldFacts`・
/// `excludedTests` の述語を作り、腕に置いた仮の `Fact(True)` の節を置き換える。
pub(super) struct PendingArmFact {
    /// 置き換える値の文脈の節の番号。
    pub(super) context: ValueCtxId,
    /// 照合する値のスロット（`ValueCtxEntry::Arg`）の節の番号。
    pub(super) scrutinee_context: ValueCtxId,
    /// 照合する値の項（`ArgSlot`。外側の局所とは同一視しない）。
    pub(super) scrutinee: Term,
    /// 欄の事実を作るパターン。単一の選択肢で根が構成子（レコードを含む）の
    /// ときだけ持ち、深いパターンの写しを避ける。
    pub(super) field_pattern: Option<Pattern>,
    /// この腕の経路の事実（Lean の `matchedTests`）。
    pub(super) matched_facts: Vec<Pred>,
    /// 事実を保留に積んだ時点の構文の節の並び。`Body::finish` では `ctx.clauses` が
    /// 既に空なので、`listAt` の署名の型変数の番号をこの並びから作る。
    pub(super) syntactic_clauses: Vec<(NodeId, usize)>,
}

/// 腕の事実の対象として値の文脈へ積む型。
///
/// 欄の事実を作りうる match では、型引数を保った型を渡す（欄の型の具体化に要る）。
/// それ以外では sort を引くだけなので、型引数を落とした浅い型にする。深い型
/// （入れ子の `List` など）の写しで処理系のスタックを使わないためである。
/// 篩の層はそのまま残す（対象の型の事実を落とさない）。
pub(super) fn observation_type(ty: &ITy, keep_args: bool) -> ITy {
    if keep_args {
        return ty.clone();
    }
    shallow_observation(ty)
}

/// 型引数を落とした観測用の型。sort と篩の層だけを保つ。
fn shallow_observation(ty: &ITy) -> ITy {
    match ty {
        ITy::Refined(refined) => ITy::Refined(Box::new(IRefinedTy {
            base: shallow_observation(&refined.base),
            binder: refined.binder.clone(),
            pred: crate::types::refine::SharedPred::clone(&refined.pred),
        })),
        ITy::Con(con, _, index) => ITy::Con(*con, Vec::new(), index.clone()),
        ITy::App(head, _) => ITy::App(*head, Vec::new()),
        ITy::Var(variable) => ITy::Var(*variable),
        ITy::Param(param) => ITy::Param(*param),
        ITy::Rigid { .. } | ITy::Fn(_) | ITy::Error => ty.clone(),
    }
}

/// match の腕の事実（Lean の `pathFacts`・`fieldFacts`・`excludedTests`）。
///
/// 対象は照合の対象のスロット（`TermVar::ArgSlot`）であり、外側の局所の束縛とは
/// 同一視しない（Lean の `.matchE` の新しい変数）。`excluded` は前に置かれた
/// ガードの無い腕の選択肢で、後の腕の否定の事実になる。
pub(super) fn arm_facts(
    ctx: &Body<'_, '_>,
    scrutinee: &Term,
    pattern: &Pattern,
    excluded: &[Pattern],
    syntactic_clauses: &[(NodeId, usize)],
) -> Vec<Pred> {
    let Some(ty) = scrutinee_slot_type(ctx, scrutinee) else {
        return Vec::new();
    };
    let excluded: Vec<PathTest> = excluded
        .iter()
        .filter_map(|pattern| excluded_test(ctx, pattern))
        .collect();
    facts_for(
        ctx,
        &ty,
        scrutinee,
        std::slice::from_ref(pattern),
        &excluded,
        syntactic_clauses,
    )
}

/// 選択肢をまとめた腕の事実。型が確定しているときの入口である。
pub(super) fn arm_facts_with_tests(
    ctx: &Body<'_, '_>,
    scrutinee: &Term,
    patterns: &[Pattern],
    excluded: &[PathTest],
    syntactic_clauses: &[(NodeId, usize)],
) -> Vec<Pred> {
    let Some(ty) = scrutinee_slot_type(ctx, scrutinee) else {
        return Vec::new();
    };
    facts_for(ctx, &ty, scrutinee, patterns, excluded, syntactic_clauses)
}

/// 腕の経路の事実（Lean の `matchedTests` と `excludedTests`）。型を読まないので
/// 生成の時点で作れる。戻り値は（この腕の試験、前の腕の除外の試験）。
pub(super) fn arm_path_facts(
    ctx: &Body<'_, '_>,
    scrutinee: &Term,
    patterns: &[Pattern],
    excluded: &[PathTest],
) -> (Vec<Pred>, Vec<Pred>) {
    let matched = matched_tests(ctx, patterns)
        .map(|tests| {
            tests
                .iter()
                .map(|test| path_test_pred(test, scrutinee))
                .collect()
        })
        .unwrap_or_default();
    let excluded_facts = excluded
        .iter()
        .map(|test| path_test_pred(test, scrutinee))
        .collect();
    (matched, excluded_facts)
}

/// 一つの腕のガードの無い選択肢から、後の腕へ渡す除外の事実を一つにまとめる
/// （Lean の `excludedTests`）。型を読まないので、生成の時点で作れる。
///
/// 前の腕の除外は、腕ごとに事実の列を写さず、前の腕の節を親とする鎖に積む。
/// 腕の数に対して二乗で積まないための入口である。
/// 選択肢ごとの試験の並びを作らずに連言へ畳む（腕ごとの小さな `match` でも
/// 確保を増やさない）。
pub(super) fn excluded_arm_pred(
    ctx: &Body<'_, '_>,
    scrutinee: &Term,
    patterns: &[Pattern],
) -> Option<Pred> {
    let mut out: Option<Pred> = None;
    for pattern in patterns {
        let Some(test) = excluded_test(ctx, pattern) else {
            continue;
        };
        let pred = path_test_pred(&test, scrutinee);
        out = Some(match out {
            None => pred,
            Some(previous) => Pred::And(Box::new(previous), Box::new(pred)),
        });
    }
    out
}

/// 照合する値のスロットの型を、値の文脈の `Arg` の節から引く。
fn scrutinee_slot_type(ctx: &Body<'_, '_>, scrutinee: &Term) -> Option<ITy> {
    let Term::Var(TermVar::ArgSlot { call, index }) = scrutinee else {
        return None;
    };
    ctx.value_contexts
        .iter()
        .find_map(|context| match &context.entry {
            ValueCtxEntry::Arg {
                call: at,
                index: at_index,
                ty,
            } if at == call && at_index == index => Some(ty.clone()),
            ValueCtxEntry::Binding { .. }
            | ValueCtxEntry::Arg { .. }
            | ValueCtxEntry::Fact { .. } => None,
        })
}

/// 確定した照合する値の型から、腕の事実を作る（Lean の `matchedTests`・
/// `fieldFacts`・`excludedTests`）。
fn facts_for(
    ctx: &Body<'_, '_>,
    ty: &ITy,
    scrutinee: &Term,
    patterns: &[Pattern],
    excluded: &[PathTest],
    syntactic_clauses: &[(NodeId, usize)],
) -> Vec<Pred> {
    let ty = ctx.solver.zonk(ty);
    // 宣言済みでない型（未確定の型・誤りの型）からは事実を作らない。Lean の
    // `C_Match` の `Ty.Declared` の前提に当たる（P1。受理を広げない側）。
    if ctx.solver.unresolved_type(&ty) || ctx.solver.contains_error(&ty) {
        return Vec::new();
    }
    let Some(sort) = slot_sort(&ty) else {
        return Vec::new();
    };
    // 対象の sort（`PathIn`・`RequestIn`）の観測は、パターンの事実を作らない
    // （Lean の `FieldRelation.Valid` が target を拒む）。
    if matches!(sort, Sort::Target(_)) {
        return Vec::new();
    }
    let mut facts = Vec::new();
    // Lean の腕の本体の事実は `fieldFacts ++ liftMany (pathFacts matched ++ Φ)`。
    if let [pattern] = patterns
        && let Some(field) = field_facts(ctx, &ty, scrutinee, pattern, syntactic_clauses)
    {
        facts.extend(field);
    }
    if let Some(tests) = matched_tests(ctx, patterns) {
        facts.extend(tests.iter().map(|test| path_test_pred(test, scrutinee)));
    }
    for test in excluded {
        facts.push(path_test_pred(test, scrutinee));
    }
    facts
}

/// Lean の `matchedTests`。全ての選択肢が同じ試験のときは一つ、そうでなければ
/// 選択肢の試験の選言を返す。試験を持たない選択肢があれば `None`（事実を作らない）。
fn matched_tests(ctx: &Body<'_, '_>, patterns: &[Pattern]) -> Option<Vec<PathTest>> {
    let first = patterns.first()?;
    let first_test = pattern_test(ctx, first)?;
    if patterns
        .iter()
        .skip(1)
        .all(|pattern| pattern_test(ctx, pattern).as_ref() == Some(&first_test))
    {
        return Some(vec![first_test]);
    }
    alternatives_test(ctx, patterns).map(|test| vec![test])
}

/// 選択肢の試験を右へ入れ子にした `Either` にする（Lean の `alternativesTest`）。
fn alternatives_test(ctx: &Body<'_, '_>, patterns: &[Pattern]) -> Option<PathTest> {
    match patterns {
        [] => None,
        [pattern] => pattern_test(ctx, pattern),
        [pattern, rest @ ..] => {
            let left = pattern_test(ctx, pattern)?;
            let right = alternatives_test(ctx, rest)?;
            Some(PathTest::Either(Box::new(left), Box::new(right)))
        }
    }
}

/// Lean の `patternTest?`。
fn pattern_test(ctx: &Body<'_, '_>, pattern: &Pattern) -> Option<PathTest> {
    match pattern {
        Pattern::Ctor(ctor) => {
            let binding = ctx.decls.reference(ctor.id)?;
            Some(PathTest::Constructor(ConName::declared(binding)))
        }
        Pattern::Record(record) => {
            let binding = ctx.decls.reference(record.id)?;
            Some(PathTest::Constructor(ConName::declared(binding)))
        }
        Pattern::Lit(lit) => {
            let literal = path_literal(ctx, lit.id)?;
            Some(PathTest::Literal(literal))
        }
        Pattern::Unit(_) => Some(PathTest::Literal(PathLiteral::Unit)),
        Pattern::Range(range) => range_test(ctx, range.id),
        Pattern::List(list) => {
            if list.before.is_empty() && list.after.is_empty() {
                if list.rest.is_none() {
                    Some(PathTest::Empty)
                } else {
                    None
                }
            } else {
                Some(PathTest::Nonempty)
            }
        }
        Pattern::Wildcard(_) | Pattern::Var(_) | Pattern::Error(_) => None,
    }
}

/// Lean の `excludedTest?`。
fn excluded_test(ctx: &Body<'_, '_>, pattern: &Pattern) -> Option<PathTest> {
    match pattern {
        Pattern::Ctor(ctor) if ctor.args.iter().all(irrefutable_field) => {
            let binding = ctx.decls.reference(ctor.id)?;
            Some(PathTest::Excluded(ConName::declared(binding)))
        }
        Pattern::Record(record) if record.fields.iter().all(|f| irrefutable_field(&f.pattern)) => {
            let binding = ctx.decls.reference(record.id)?;
            Some(PathTest::Excluded(ConName::declared(binding)))
        }
        Pattern::Lit(lit) => {
            let literal = path_literal(ctx, lit.id)?;
            Some(PathTest::Negated(Box::new(PathTest::Literal(literal))))
        }
        Pattern::Unit(_) => Some(PathTest::Negated(Box::new(PathTest::Literal(
            PathLiteral::Unit,
        )))),
        Pattern::Range(range) => {
            let test = range_test(ctx, range.id)?;
            Some(PathTest::Negated(Box::new(test)))
        }
        Pattern::List(list)
            if list.before.is_empty() && list.rest.is_none() && list.after.is_empty() =>
        {
            Some(PathTest::Nonempty)
        }
        Pattern::Ctor(_)
        | Pattern::Record(_)
        | Pattern::List(_)
        | Pattern::Wildcard(_)
        | Pattern::Var(_)
        | Pattern::Error(_) => None,
    }
}

/// 変数とワイルドカードだけの欄（Lean の `irrefutableField`）。
fn irrefutable_field(pattern: &Pattern) -> bool {
    matches!(pattern, Pattern::Wildcard(_) | Pattern::Var(_))
}

/// 範囲のパターンの試験。整数と文字だけを持つ。
fn range_test(ctx: &Body<'_, '_>, id: NodeId) -> Option<PathTest> {
    match ctx.decls.out.range_bounds.get(id)? {
        (ConstValue::Integer(lo), ConstValue::Integer(hi)) => {
            Some(PathTest::IntegerRange(*lo, *hi))
        }
        (ConstValue::Character(lo), ConstValue::Character(hi)) => {
            Some(PathTest::CharacterRange(*lo, *hi))
        }
        _ => None,
    }
}

/// リテラルのパターンの値（Lean の `pathLiteral?`）。
fn path_literal(ctx: &Body<'_, '_>, id: NodeId) -> Option<PathLiteral> {
    match ctx.decls.out.lit_values.get(id)? {
        ConstValue::Integer(value) => Some(PathLiteral::Integer(*value)),
        ConstValue::Character(value) => Some(PathLiteral::Character(*value)),
        ConstValue::Boolean(value) => Some(PathLiteral::Boolean(*value)),
        ConstValue::String(value) => Some(PathLiteral::String(value.clone())),
        ConstValue::Unit => Some(PathLiteral::Unit),
        ConstValue::Integer8(_)
        | ConstValue::Integer16(_)
        | ConstValue::Integer32(_)
        | ConstValue::UnsignedInteger16(_)
        | ConstValue::UnsignedInteger32(_)
        | ConstValue::UnsignedInteger64(_)
        | ConstValue::Float32(_)
        | ConstValue::Float(_)
        | ConstValue::Byte(_)
        | ConstValue::Decimal(_)
        | ConstValue::Ctor { .. }
        | ConstValue::List(_)
        | ConstValue::Map(_)
        | ConstValue::Set(_) => None,
    }
}

/// パターンの試験（Lean の `PathTest`）。
#[derive(Clone, PartialEq, Debug)]
pub(super) enum PathTest {
    Constructor(ConName),
    Nonempty,
    Excluded(ConName),
    Literal(PathLiteral),
    IntegerRange(i64, i64),
    CharacterRange(char, char),
    Empty,
    Negated(Box<PathTest>),
    Either(Box<PathTest>, Box<PathTest>),
}

/// リテラルの試験（Lean の `PathLiteral`）。
#[derive(Clone, PartialEq, Debug)]
pub(super) enum PathLiteral {
    Integer(i64),
    Character(char),
    Boolean(bool),
    String(String),
    Unit,
}

/// 試験の述語（Lean の `PathTest.predicate`）。
fn path_test_pred(test: &PathTest, scrutinee: &Term) -> Pred {
    match test {
        PathTest::Constructor(constructor) => Pred::ConstructorIs {
            value: scrutinee.clone(),
            constructor: constructor.clone(),
        },
        PathTest::Nonempty => Pred::Lt(
            Term::Integer(0),
            Term::Measure(Measure::ListLength, Box::new(scrutinee.clone())),
        ),
        PathTest::Excluded(constructor) => Pred::Not(Box::new(Pred::ConstructorIs {
            value: scrutinee.clone(),
            constructor: constructor.clone(),
        })),
        PathTest::Literal(literal) => literal_pred(literal, scrutinee),
        PathTest::IntegerRange(lo, hi) => Pred::And(
            Box::new(Pred::Le(Term::Integer(i128::from(*lo)), scrutinee.clone())),
            Box::new(Pred::Le(scrutinee.clone(), Term::Integer(i128::from(*hi)))),
        ),
        PathTest::CharacterRange(lo, hi) => Pred::And(
            Box::new(Pred::Compare {
                sort: Sort::Character,
                op: Comparison::Le,
                left: Term::Character(*lo),
                right: scrutinee.clone(),
            }),
            Box::new(Pred::Compare {
                sort: Sort::Character,
                op: Comparison::Le,
                left: scrutinee.clone(),
                right: Term::Character(*hi),
            }),
        ),
        PathTest::Empty => Pred::Eq(
            Term::Measure(Measure::ListLength, Box::new(scrutinee.clone())),
            Term::Integer(0),
        ),
        PathTest::Negated(test) => Pred::Not(Box::new(path_test_pred(test, scrutinee))),
        PathTest::Either(left, right) => Pred::Or(
            Box::new(path_test_pred(left, scrutinee)),
            Box::new(path_test_pred(right, scrutinee)),
        ),
    }
}

/// リテラルの述語（Lean の `PathLiteral.predicate`）。
fn literal_pred(literal: &PathLiteral, scrutinee: &Term) -> Pred {
    match literal {
        PathLiteral::Integer(value) => {
            Pred::Eq(scrutinee.clone(), Term::Integer(i128::from(*value)))
        }
        PathLiteral::Character(value) => Pred::Compare {
            sort: Sort::Character,
            op: Comparison::Eq,
            left: scrutinee.clone(),
            right: Term::Character(*value),
        },
        PathLiteral::Boolean(value) => Pred::Compare {
            sort: Sort::Boolean,
            op: Comparison::Eq,
            left: scrutinee.clone(),
            right: Term::Boolean(*value),
        },
        PathLiteral::String(value) => Pred::Compare {
            sort: Sort::String,
            op: Comparison::Eq,
            left: scrutinee.clone(),
            right: Term::String(value.as_str().into()),
        },
        PathLiteral::Unit => Pred::Compare {
            sort: Sort::Unit,
            op: Comparison::Eq,
            left: scrutinee.clone(),
            right: Term::Unit,
        },
    }
}

/// 腕の欄の関係（Lean の `inferFieldLinks`・`FieldLink.predicate`）。
///
/// 単一の選択肢で、根が構成子（レコードを含む）のパターンだけを対象にする。
/// 複数の選択肢では、束縛の位置が選択肢ごとに変わるので欄の関係を作らない
/// （Lean の `inferFieldLinks` も `alts = [alt]` のときだけ作る）。
fn field_facts(
    ctx: &Body<'_, '_>,
    ty: &ITy,
    scrutinee: &Term,
    pattern: &Pattern,
    syntactic_clauses: &[(NodeId, usize)],
) -> Option<Vec<Pred>> {
    if let Pattern::List(list) = pattern {
        return list_field_facts(ctx, ty, scrutinee, list, syntactic_clauses);
    }
    if !matches!(pattern, Pattern::Ctor(_) | Pattern::Record(_)) {
        return None;
    }
    let mut route = Vec::new();
    let mut links = Vec::new();
    collect_field_links(ctx, pattern, ty, scrutinee, &mut route, &mut links);
    if links.is_empty() {
        return None;
    }
    let mut facts = Vec::with_capacity(links.len());
    for link in links {
        if !relation_enabled(Some(&link.sort), &link.constructors) {
            continue;
        }
        let Some(fact) = field_relation_pred(
            &link.sort,
            &link.constructors,
            link.measure,
            &link.left,
            &link.right,
        ) else {
            continue;
        };
        facts.push(fact);
    }
    Some(facts)
}

/// 篩を外した型を、記号の署名の消した型引数（Lean の `ErasedTy`）へ写す。
struct EraseScope<'a> {
    type_order: &'a [usize],
    clauses: &'a [(NodeId, usize)],
}

fn erased_ty(scope: &EraseScope<'_>, ty: &ITy) -> crate::types::refine::ErasedTy {
    use crate::types::refine::ErasedTy;
    match ty {
        ITy::Refined(refined) => erased_ty(scope, &refined.base),
        ITy::Con(TyCon::Adt(data), args, _) => ErasedTy::Data {
            name: format!("data:{}", data.0).into(),
            arguments: args.iter().map(|arg| erased_ty(scope, arg)).collect(),
        },
        ITy::Con(TyCon::Builtin(id), args, _) => match *id {
            B::LIST => ErasedTy::List(Box::new(
                args.first()
                    .map(|arg| erased_ty(scope, arg))
                    .unwrap_or(ErasedTy::Other),
            )),
            B::MAP => {
                let mut iter = args.iter();
                let key = iter
                    .next()
                    .map(|arg| erased_ty(scope, arg))
                    .unwrap_or(ErasedTy::Other);
                let value = iter
                    .next()
                    .map(|arg| erased_ty(scope, arg))
                    .unwrap_or(ErasedTy::Other);
                ErasedTy::Map(Box::new(key), Box::new(value))
            }
            B::SET => ErasedTy::Set(Box::new(
                args.first()
                    .map(|arg| erased_ty(scope, arg))
                    .unwrap_or(ErasedTy::Other),
            )),
            _ => match super::decls::sort_of_ty(&Ty::Con(
                TyCon::Builtin(*id),
                Vec::new(),
                RangeIndex::TOP,
            )) {
                Some(sort) => ErasedTy::Sort(sort),
                None => ErasedTy::Other,
            },
        },
        // 交換の書き出し（`Surface::type_index` と `ty_mode` の `Rigid`）と同じ写しで
        // 番号を作る。外側の型パラメータは実装の並べ替え `type_order` を通し、
        // `handle` の節を囲む間は節の型パラメータの数だけ内側へずらす。節の型パラメータは、
        // その節より内側の節の数の分だけずらす。
        ITy::Param(index) => {
            let index = usize::try_from(*index).unwrap_or(usize::MAX);
            let mapped = scope.type_order.get(index).copied().unwrap_or(index);
            let offset: usize = scope.clauses.iter().map(|(_, count)| *count).sum();
            ErasedTy::TVar(u32::try_from(mapped.saturating_add(offset)).unwrap_or(u32::MAX))
        }
        ITy::Rigid { clause, index } => {
            let mut offset = 0usize;
            let mut found = false;
            for (node, count) in scope.clauses.iter().rev() {
                if node == clause {
                    found = true;
                    break;
                }
                offset = offset.saturating_add(*count);
            }
            let index = usize::try_from(*index).unwrap_or(usize::MAX);
            let index = if found {
                offset.saturating_add(index)
            } else {
                index
            };
            ErasedTy::TVar(u32::try_from(index).unwrap_or(u32::MAX))
        }
        ITy::Con(TyCon::External(_), _, _)
        | ITy::Var(_)
        | ITy::Fn(_)
        | ITy::App(..)
        | ITy::Error => ErasedTy::Other,
    }
}

/// 要素の型が data のとき、`listAt` の署名に持たせる名前と消した型引数。
fn element_result_data(
    ctx: &Body<'_, '_>,
    ty: &ITy,
    sort: &Sort,
    syntactic_clauses: &[(NodeId, usize)],
) -> Option<(std::sync::Arc<str>, Vec<crate::types::refine::ErasedTy>)> {
    if !matches!(sort, Sort::Data) {
        return None;
    }
    let mut core = ty;
    while let ITy::Refined(refined) = core {
        core = &refined.base;
    }
    let ITy::Con(TyCon::Adt(data), args, _) = core else {
        return None;
    };
    let scope = EraseScope {
        type_order: &ctx.type_order,
        clauses: syntactic_clauses,
    };
    Some((
        format!("data:{}", data.0).into(),
        args.iter().map(|arg| erased_ty(&scope, arg)).collect(),
    ))
}

#[cfg(test)]
pub(super) fn erased_ty_for_test(
    type_order: &[usize],
    clauses: &[(NodeId, usize)],
    ty: &ITy,
) -> crate::types::refine::ErasedTy {
    let scope = EraseScope {
        type_order,
        clauses,
    };
    erased_ty(&scope, ty)
}

/// リストのパターン単独の腕の事実（Lean の `inferFieldLinks` のリストの枝）。
/// 前の直接の変数を左から、残りの束縛、後ろの直接の変数を左から並べる。
/// `[..rest]` と `[]` のように前後が空なら、事実を作らない。
fn list_field_facts(
    ctx: &Body<'_, '_>,
    ty: &ITy,
    scrutinee: &Term,
    list: &crate::syntax::ast::ListPat,
    syntactic_clauses: &[(NodeId, usize)],
) -> Option<Vec<Pred>> {
    if list.before.is_empty() && list.after.is_empty() {
        return None;
    }
    let elem_info = super::context::list_element_raw(ty).and_then(|elem| {
        let elem = ctx.solver.zonk(elem);
        if ctx.solver.unresolved_type(&elem) || ctx.solver.contains_error(&elem) {
            return None;
        }
        let sort = slot_sort(&elem)?;
        if matches!(sort, Sort::Target(_)) {
            return None;
        }
        let constructors = slot_constructors(&elem, &ctx.decls.out.adts);
        if !relation_enabled(Some(&sort), &constructors) {
            return None;
        }
        let result_data = element_result_data(ctx, &elem, &sort, syntactic_clauses);
        Some((sort, constructors, result_data))
    });
    let mut facts = Vec::new();
    let push_element = |pattern: &Pattern, index: Term, facts: &mut Vec<Pred>| {
        let Pattern::Var(variable) = pattern else {
            return;
        };
        let Some((sort, constructors, result_data)) = &elem_info else {
            return;
        };
        let Some(binding) = ctx.decls.binding(variable.id) else {
            return;
        };
        let right =
            crate::types::refine::list_at_app(sort, scrutinee.clone(), index, result_data.clone());
        if let Some(fact) = field_relation_pred(
            sort,
            constructors,
            None,
            &Term::Var(TermVar::Local(binding)),
            &right,
        ) {
            facts.push(fact);
        }
    };
    for (position, pattern) in list.before.iter().enumerate() {
        push_element(pattern, Term::Integer(position as i128), &mut facts);
    }
    if let Some(rest) = &list.rest
        && rest.name.is_some()
        && let Some(binding) = ctx.decls.binding(rest.id)
    {
        let stop = Term::Add(
            Box::new(Term::Measure(
                Measure::ListLength,
                Box::new(scrutinee.clone()),
            )),
            Box::new(Term::Neg(Box::new(Term::Integer(list.after.len() as i128)))),
        );
        let right = crate::types::refine::list_slice_app(
            scrutinee.clone(),
            Term::Integer(list.before.len() as i128),
            stop,
        );
        facts.push(Pred::ObsEq(
            Sort::List,
            Term::Var(TermVar::Local(binding)),
            right,
        ));
    }
    for (position, pattern) in list.after.iter().enumerate() {
        let back = list.after.len().saturating_sub(position) as i128;
        let index = Term::Add(
            Box::new(Term::Measure(
                Measure::ListLength,
                Box::new(scrutinee.clone()),
            )),
            Box::new(Term::Neg(Box::new(Term::Integer(back)))),
        );
        push_element(pattern, index, &mut facts);
    }
    if facts.is_empty() { None } else { Some(facts) }
}

/// 一つの欄の関係の材料（Lean の `FieldLink`）。左辺は束縛した変数、右辺は
/// 照合する値の欄の項である。
struct FieldLinkFact {
    sort: Sort,
    constructors: Vec<ConName>,
    measure: Option<Measure>,
    left: Term,
    right: Term,
}

/// 束縛の経路を辿り、束縛した変数と照合する値の欄の項の関係を集める
/// （Lean の `binderRoutes`）。
fn collect_field_links(
    ctx: &Body<'_, '_>,
    pattern: &Pattern,
    ty: &ITy,
    scrutinee: &Term,
    route: &mut Vec<FieldRef>,
    out: &mut Vec<FieldLinkFact>,
) {
    match pattern {
        Pattern::Var(variable) => {
            if route.is_empty() {
                return;
            }
            let zonked = ctx.solver.zonk(ty);
            if ctx.solver.unresolved_type(&zonked) || ctx.solver.contains_error(&zonked) {
                return;
            }
            let Some(sort) = slot_sort(&zonked) else {
                return;
            };
            if matches!(sort, Sort::Target(_)) {
                return;
            }
            let Some(binding) = ctx.decls.binding(variable.id) else {
                return;
            };
            let constructors = slot_constructors(&zonked, &ctx.decls.out.adts);
            if sort == Sort::Data && constructors.is_empty() {
                return;
            }
            let measure = match sort {
                Sort::List => Some(Measure::ListLength),
                Sort::Bytes => Some(Measure::BytesLength),
                Sort::Map => Some(Measure::MapSize),
                Sort::Set => Some(Measure::SetSize),
                Sort::Integer
                | Sort::Character
                | Sort::Float64
                | Sort::Float32
                | Sort::Decimal
                | Sort::Boolean
                | Sort::Unit
                | Sort::String
                | Sort::Data
                | Sort::Target(_) => None,
            };
            out.push(FieldLinkFact {
                sort,
                constructors,
                measure,
                left: Term::Var(TermVar::Local(binding)),
                right: route_term(scrutinee, route),
            });
        }
        Pattern::Ctor(ctor) => {
            let Some(binding) = ctx.decls.reference(ctor.id) else {
                return;
            };
            let Some((owner, args)) = core_data_args(ctx, ty) else {
                return;
            };
            let Some(fields) = constructor_field_types(ctx, owner, binding, &args) else {
                return;
            };
            if fields.len() != ctor.args.len() {
                return;
            }
            for (position, (argument, field)) in ctor.args.iter().zip(&fields).enumerate() {
                let Some(reference) = field_ref(ctx, owner, binding, position, field) else {
                    continue;
                };
                route.push(reference);
                collect_field_links(ctx, argument, field, scrutinee, route, out);
                route.pop();
            }
        }
        Pattern::Record(record) => {
            let Some(binding) = ctx.decls.reference(record.id) else {
                return;
            };
            let Some((owner, args)) = core_data_args(ctx, ty) else {
                return;
            };
            if owner != binding {
                return;
            }
            let Some(declared) = ctx.decls.out.adts.get(binding) else {
                return;
            };
            let Some(fields) = declared.record.as_ref() else {
                return;
            };
            let Some(field_types) = constructor_field_types(ctx, owner, binding, &args) else {
                return;
            };
            if field_types.len() != fields.len() {
                return;
            }
            for (position, (field, field_ty)) in fields.iter().zip(&field_types).enumerate() {
                let Some(reference) = field_ref(ctx, binding, binding, position, field_ty) else {
                    continue;
                };
                route.push(reference);
                if let Some(written) = record
                    .fields
                    .iter()
                    .find(|written| written.name.text == field.name)
                {
                    collect_field_links(ctx, &written.pattern, field_ty, scrutinee, route, out);
                }
                route.pop();
            }
        }
        Pattern::Wildcard(_)
        | Pattern::Unit(_)
        | Pattern::Lit(_)
        | Pattern::Range(_)
        | Pattern::List(_)
        | Pattern::Error(_) => {}
    }
}

/// 欄の宣言の位置と sort から、観測の参照を作る。sort を持たない欄は経路を止める
/// （Lean の `binderRoutesList` の `type.sort?` が `none` の枝）。
fn field_ref(
    ctx: &Body<'_, '_>,
    owner: BindingId,
    constructor: BindingId,
    position: usize,
    ty: &ITy,
) -> Option<FieldRef> {
    let zonked = ctx.solver.zonk(ty);
    let sort = slot_sort(&zonked)?;
    if matches!(sort, Sort::Target(_)) {
        return None;
    }
    let position = u32::try_from(position).ok()?;
    Some(FieldRef {
        owner,
        constructor,
        position,
        result: sort,
    })
}

/// 照合する値（又は欄の値）の芯が data なら、宣言と型引数を返す（Lean の
/// `ty.norm.core = .data owner ts`）。
fn core_data_args(ctx: &Body<'_, '_>, ty: &ITy) -> Option<(BindingId, Vec<ITy>)> {
    let mut core = ctx.solver.zonk(ty);
    while let ITy::Refined(refined) = core {
        core = refined.base;
    }
    let ITy::Con(TyCon::Adt(data), args, _) = core else {
        return None;
    };
    Some((data, args))
}

/// 構成子の宣言した欄の型を、照合する値の型引数で具体化する（Lean の
/// `FieldRef` の経路の型 `a.subst ts []`）。
fn constructor_field_types(
    ctx: &Body<'_, '_>,
    owner: BindingId,
    binding: BindingId,
    args: &[ITy],
) -> Option<Vec<ITy>> {
    let declared = ctx.decls.out.adts.get(owner)?;
    let constructor = declared.ctors.iter().find(|c| c.binding == binding)?;
    let args: Vec<IArg> = args.iter().cloned().map(IArg::Ty).collect();
    Some(
        constructor
            .fields
            .iter()
            .map(|ty| super::context::substitute(ty, &args, &[]))
            .collect(),
    )
}

/// 欄の項の連鎖の根（照合する値のスロット）に、経路を左から順に適用する
/// （Lean の `routeTerm`）。
fn route_term(scrutinee: &Term, route: &[FieldRef]) -> Term {
    let mut term = scrutinee.clone();
    for reference in route {
        term = Term::Field(reference.clone(), Box::new(term));
    }
    term
}

/// 欄の関係の述語（Lean の `fieldRelation`）。本体の予算によらず同じ事実を
/// 前提にするため、別に計上する。作れなければその事実を加えずに葉を判定する
/// （設計書 02-05「Branch and matching facts」）。
fn field_relation_pred(
    sort: &Sort,
    constructors: &[ConName],
    measure: Option<Measure>,
    left: &Term,
    right: &Term,
) -> Option<Pred> {
    crate::proof::steps::with_meter(
        FIELD_RELATION_BUILD_STEPS,
        crate::proof::steps::NoRecord,
        |meter| {
            crate::proof::builtin::field::field_relation(
                sort,
                constructors,
                measure,
                left,
                right,
                crate::proof::steps::Phase::Normalize,
                meter,
            )
        },
    )
    .0
    .ok()
}

#[cfg(test)]
mod guide_formation_tests {
    use super::*;
    use crate::base::BindingId;
    use crate::types::Ty;
    use crate::types::builtin::RangeIndex;

    fn integer_ty() -> Ty {
        Ty::Con(TyCon::Builtin(B::INTEGER), Vec::new(), RangeIndex::TOP)
    }

    #[test]
    fn guide_type_supported_rejects_effect_rows() {
        let function = ITy::Fn(Box::new(IFnTy {
            contract: super::super::infer::IContract::Known(Vec::new()),
            params: Vec::new(),
            ret: ITy::Param(0),
            effect: IEffect::default(),
        }));
        assert!(!guide_type_supported(&function));
        assert!(guide_type_supported(&ITy::Con(
            TyCon::Builtin(B::INTEGER),
            Vec::new(),
            RangeIndex::TOP,
        )));
    }

    #[test]
    fn guide_formation_checks_sorts_and_declared_projection() {
        let adts = AdtTable::default();
        let base = integer_ty();
        let valid = IRefinedTy {
            base: ITy::Con(TyCon::Builtin(B::INTEGER), Vec::new(), RangeIndex::TOP),
            binder: crate::types::refine::BinderName("v".to_owned()),
            pred: crate::types::refine::SharedPred::new(Pred::Lt(
                Term::Integer(0),
                Term::Var(TermVar::Bound(0)),
            )),
        };
        assert!(guide_formation_ok(
            &adts,
            &base,
            &valid,
            &std::collections::HashMap::new()
        ));
        let bad_sort = IRefinedTy {
            pred: crate::types::refine::SharedPred::new(Pred::Eq(
                Term::Boolean(true),
                Term::Integer(0),
            )),
            ..valid.clone()
        };
        assert!(!guide_formation_ok(
            &adts,
            &base,
            &bad_sort,
            &std::collections::HashMap::new()
        ));
        let undeclared = IRefinedTy {
            pred: crate::types::refine::SharedPred::new(Pred::Eq(
                Term::Var(TermVar::Bound(0)),
                Term::Field(
                    FieldRef {
                        owner: BindingId(99),
                        constructor: BindingId(100),
                        position: 0,
                        result: Sort::Integer,
                    },
                    Box::new(Term::Var(TermVar::Bound(0))),
                ),
            )),
            ..valid.clone()
        };
        assert!(!guide_formation_ok(
            &adts,
            &base,
            &undeclared,
            &std::collections::HashMap::new()
        ));
        let with_local = IRefinedTy {
            pred: crate::types::refine::SharedPred::new(Pred::Le(
                Term::Var(TermVar::Local(BindingId(1))),
                Term::Var(TermVar::Bound(0)),
            )),
            ..valid.clone()
        };
        let mut locals = std::collections::HashMap::new();
        locals.insert(BindingId(1), Sort::Integer);
        assert!(auto_guide_formation_ok(&adts, &base, &with_local, &locals));
        assert!(!auto_guide_formation_ok(
            &adts,
            &base,
            &with_local,
            &std::collections::HashMap::new()
        ));
        let with_slot = IRefinedTy {
            pred: crate::types::refine::SharedPred::new(Pred::Eq(
                Term::Var(TermVar::Bound(0)),
                Term::Var(TermVar::ArgSlot {
                    call: crate::base::NodeId(1),
                    index: 0,
                }),
            )),
            ..valid
        };
        assert!(!auto_guide_formation_ok(&adts, &base, &with_slot, &locals));
    }
}
