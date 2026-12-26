//! コードの探索の検査（`benitoite ide`）だけが使う、本体ごとのエフェクトの出どころの表。
//!
//! エフェクトの検査は、式ごとに包含の制約（`sub ⊆ sup`）を作って解き、解いた制約を `Solver` に残す
//! （設計書 02-05「Constraint solving」）。この表は制約を作る側を変えず、本体を検査し終えた時点の制約を
//! 本体のエフェクトの行の変数から逆に辿って作る。辿る道は `Solver::effect_inputs` と同じく、行き先の行の
//! 変数から出どころの行の変数への辺であり、呼ばれないラムダの潜在のエフェクトは含まない。出どころの
//! 要素は、辿った制約の `sub` の固定の要素（関数の型の宣言したエフェクト、`with` の `State`、
//! `try ... or die` の `Process.Exit` など）である。
//!
//! 出どころの種類と位置は、辿った道の制約の理由で決める。
//! - 呼び出しのエフェクトを本体へ流す制約（`CallEffect`）を通った要素は、その呼び出しの位置の出どころ。
//!   道に二つ以上の呼び出しがある（関数の値の呼び出しの先のラムダの本体の呼び出し）ときは、一番外の
//!   呼び出しの位置にする。呼ぶ束縛（操作か、関数か、型クラスのメソッドか）は、位置から呼び出しの式を
//!   引く側が決める。
//! - 引数の関数の値を引数の型へ流す制約（`CallArg`）を通った要素は、エフェクトの変数の具体化で、
//!   その引数の位置の出どころ（ラムダの引数なら、ラムダの本体の呼び出しも同じ節にまとめる）。
//! - `with` の解放の `State`（`WithState`）と、`try ... or die` の `Process.Exit`（固定の要素を直接
//!   流す `CallEffect`）は、呼び出しでない構文の出どころ。
//! - パイプの右辺の部分適用（`x |> f(value: _, extra: g())`）は、生成したラムダをその場で呼ぶ。ラムダの
//!   潜在のエフェクトのうち、部分適用の本体の呼び出し（構造の包含の `CallEffect`）から入る要素はパイプの
//!   位置の出どころにする。呼ぶ式と固定の引数の評価から入る要素（`g()` の呼び出し、`with`、
//!   `try ... or die`）は、パイプにまとめず、その式の中の呼び出しや構文の位置の出どころにする。
//! - `handle` の本体を節の外へ流す制約（`HandleBody`）が固定の要素に持つエフェクトは、その `handle` が
//!   捕まえる。その下の要素には捕まえた `handle` の位置を添える。
//! - `lazy` の本体を純粋に限る制約（`LazyBody`）は行き先に行の変数を持たないので、辿らない。

use std::collections::{BTreeMap, HashSet};

use super::infer::{EffectRelation, IEffect, ReasonKind};
use super::solve::Solver;
use crate::base::Span;
use crate::types::{EffectName, EffectSet};

/// 出どころの種類。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum EffectOriginKind {
    /// 呼び出し（エフェクトの操作、関数、型クラスのメソッド、関数の値）。位置は呼び出しの式
    Call,
    /// エフェクトの変数の具体化。位置は関数の値を渡した引数の式
    Instantiation,
    /// `with` の解放の `State`。位置は `with` の式
    With,
    /// `try ... or die` の `Process.Exit`。位置は `die` の字句
    Die,
}

/// 出どころの節一つ。要素は一つのエフェクトである。
#[derive(Clone, PartialEq, Debug)]
pub struct EffectOrigin {
    pub kind: EffectOriginKind,
    /// 節の位置
    pub span: Span,
    /// 具体化の節では、引数を渡した呼び出しの位置
    pub call: Option<Span>,
    /// 一つの要素だけを持つエフェクトの集合（型付きの失敗の型は確定した型）
    pub effect: EffectSet,
    /// この要素を捕まえた `handle` の式の位置（内側の `handle` を選ぶ）
    pub handled_by: Option<Span>,
}

// 辿る途中の状態。同じ行の変数でも、通った呼び出し・引数・`handle` が違えば別の道として辿る。
#[derive(Clone, PartialEq, Eq, Hash)]
struct Path {
    call: Option<Span>,
    argument: Option<(Span, Option<Span>)>,
    handles: Vec<Handled>,
    // 一番外の呼び出しの `CallEffect` から、呼ぶ値の関数の型の一致（その呼び出しか、右辺の部分適用の式の
    // 位置の制約）だけを通って来た間の、その呼び出しの位置。パイプが右辺の部分適用のラムダを呼ぶ所を見分ける。
    entered: Option<Span>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Handled {
    names: Vec<EffectName>,
    failures: bool,
    span: Span,
}

/// 行の変数 `root` へ流れ込むエフェクトの出どころを、本体の制約から集める。同じ位置・種類・要素の節は一つにする。
pub(super) fn origins(solver: &Solver, root: &IEffect) -> Vec<EffectOrigin> {
    let constraints = solver.effect_constraints();
    let mut into: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    // 部分適用の生成したラムダの潜在のエフェクトの行と、部分適用の呼び出しの式の位置。部分適用の本体の
    // 呼び出しだけが、構造の包含の `CallEffect` でその行へ流れる（`calls::generate`）
    let mut partial: BTreeMap<u32, Span> = BTreeMap::new();
    for (index, (sub, sup, reason, _, relation)) in constraints.iter().enumerate() {
        if let Some(row) = sup.var {
            into.entry(row.0).or_default().push(index);
            if body_call(sub, &reason.kind, *relation) {
                partial.insert(row.0, reason.span);
            }
        }
    }
    let mut out: Vec<EffectOrigin> = Vec::new();
    let mut seen: HashSet<(u32, Path)> = HashSet::new();
    let start = Path {
        call: None,
        argument: None,
        handles: Vec::new(),
        entered: None,
    };
    let mut pending: Vec<(u32, Path)> = root.var.map(|row| (row.0, start)).into_iter().collect();
    while let Some((row, path)) = pending.pop() {
        if !seen.insert((row, path.clone())) {
            continue;
        }
        // パイプがその右辺の部分適用のラムダを呼ぶ所（呼び出しの式が部分適用の式を含む）なら、部分適用の式の位置。
        // 部分適用をすぐに呼ぶ式（`f(value: _, extra: num())(1)`）も、呼び出しの式が部分適用の式を含むので同じに扱う
        let applied = partial
            .get(&row)
            .copied()
            .filter(|written| path.entered.is_some_and(|call| within(*written, call)));
        for index in into.get(&row).into_iter().flatten() {
            let Some((sub, sup, reason, _, relation)) = constraints.get(*index) else {
                continue;
            };
            // 固定の要素を持たない、行から同じ行への制約（関数の型の一致が同じ潜在のエフェクトどうしに作るもの）は、
            // 新しい要素を運ばず、道の状態だけを変えて同じ行へ戻すので辿らない
            if sub.var.map(|source| source.0) == Some(row)
                && no_elements(sub)
                && reason.kind != ReasonKind::HandleBody
            {
                continue;
            }
            let mut next = path.clone();
            // パイプと部分適用の式の位置の制約（関数の型の一致）は、パイプが部分適用のラムダを呼ぶ道のまま辿る
            next.entered = path.entered.filter(|call| {
                reason.kind != ReasonKind::CallEffect
                    && (*call == reason.span || applied == Some(reason.span))
            });
            // 部分適用の中の式（呼ぶ式と固定の引数）の評価は、パイプの呼び出しにまとめず、その式の中の位置の
            // 出どころにする
            if applied.is_some_and(|written| reason.span != written && within(reason.span, written))
                && !body_call(sub, &reason.kind, *relation)
            {
                next.call = None;
                next.entered = None;
                next.argument = None;
            }
            // 一番外の呼び出しを残す（関数の値の呼び出しの先のラムダの本体の呼び出しは、その呼び出しの節にまとめる）
            if reason.kind == ReasonKind::CallEffect && sub.var.is_some() && next.call.is_none() {
                next.call = Some(reason.span);
                next.entered = Some(reason.span);
            }
            if matches!(reason.kind, ReasonKind::CallArg { .. }) && next.argument.is_none() {
                next.argument = Some((reason.span, path.call));
            }
            if reason.kind == ReasonKind::HandleBody
                && (!sup.fixed.names.is_empty() || !sup.failures.is_empty())
            {
                next.handles.push(Handled {
                    names: sup.fixed.names.clone(),
                    failures: !sup.failures.is_empty(),
                    span: reason.span,
                });
            }
            leaf(solver, sub, &reason.kind, reason.span, &next, &mut out);
            if let Some(source) = sub.var {
                pending.push((source.0, next));
            }
        }
    }
    out
}

// 制約の `sub` が固定の要素（名前・変数・失敗）を持たないか。
fn no_elements(sub: &IEffect) -> bool {
    sub.fixed.names.is_empty()
        && sub.fixed.vars.is_empty()
        && sub.fixed.failures.is_empty()
        && sub.failures.is_empty()
}

// 位置 `inner` が位置 `outer` の中にあるか（同じ位置を含む）。
fn within(inner: Span, outer: Span) -> bool {
    inner.file == outer.file && outer.start <= inner.start && inner.end <= outer.end
}

// 部分適用の本体の呼び出しのエフェクトを、生成したラムダの潜在のエフェクトへ流す制約か。
fn body_call(sub: &IEffect, kind: &ReasonKind, relation: EffectRelation) -> bool {
    *kind == ReasonKind::CallEffect && relation == EffectRelation::Structural && sub.var.is_some()
}

// 制約の `sub` の固定の要素を、道の状態から種類と位置を決めて節にする。
fn leaf(
    solver: &Solver,
    sub: &IEffect,
    reason: &ReasonKind,
    reason_span: Span,
    path: &Path,
    out: &mut Vec<EffectOrigin>,
) {
    if no_elements(sub) {
        return;
    }
    let (kind, span, call) = match (path.argument, path.call) {
        (Some((argument, call)), _) => (EffectOriginKind::Instantiation, argument, call),
        (None, Some(call)) => (EffectOriginKind::Call, call, None),
        (None, None) if *reason == ReasonKind::WithState => {
            (EffectOriginKind::With, reason_span, None)
        }
        (None, None) if *reason == ReasonKind::CallEffect && sub.var.is_none() => {
            (EffectOriginKind::Die, reason_span, None)
        }
        (None, None) => (EffectOriginKind::Call, reason_span, None),
    };
    let set = solver.finalize_effect(&IEffect {
        failures: sub.failures.clone(),
        fixed: sub.fixed.clone(),
        var: None,
    });
    let mut push = |effect: EffectSet, name: Option<&EffectName>, failure: bool| {
        let handled_by = path
            .handles
            .iter()
            .rev()
            .find(|handled| match name {
                Some(name) => handled.names.iter().any(|other| same_name(name, other)),
                None => failure && handled.failures,
            })
            .map(|handled| handled.span);
        let origin = EffectOrigin {
            kind,
            span,
            call,
            effect,
            handled_by,
        };
        if !out.contains(&origin) {
            out.push(origin);
        }
    };
    for name in &set.names {
        push(
            EffectSet {
                failures: vec![],
                names: vec![name.clone()],
                vars: vec![],
            },
            Some(name),
            false,
        );
    }
    for var in &set.vars {
        push(
            EffectSet {
                failures: vec![],
                names: vec![],
                vars: vec![*var],
            },
            None,
            false,
        );
    }
    for failure in &set.failures {
        push(
            EffectSet {
                failures: vec![failure.clone()],
                names: vec![],
                vars: vec![],
            },
            None,
            true,
        );
    }
}

// 名前が同じエフェクトか（範囲は比べない。`handle` は範囲によらず名前で捕まえる）。
fn same_name(left: &EffectName, right: &EffectName) -> bool {
    match (left, right) {
        (EffectName::Builtin(left, _), EffectName::Builtin(right, _)) => left == right,
        (EffectName::User(left, _), EffectName::User(right, _)) => left == right,
        (EffectName::Builtin(..), EffectName::User(..))
        | (EffectName::User(..), EffectName::Builtin(..)) => false,
    }
}
