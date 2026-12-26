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
//! - `handle` の本体を節の外へ流す制約（`HandleBody`）が固定の要素に持つエフェクトは、その `handle` が
//!   捕まえる。その下の要素には捕まえた `handle` の位置を添える。
//! - `lazy` の本体を純粋に限る制約（`LazyBody`）は行き先に行の変数を持たないので、辿らない。

use std::collections::{BTreeMap, HashSet};

use super::infer::{IEffect, ReasonKind};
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
    for (index, (_, sup, _, _, _)) in constraints.iter().enumerate() {
        if let Some(row) = sup.var {
            into.entry(row.0).or_default().push(index);
        }
    }
    let mut out: Vec<EffectOrigin> = Vec::new();
    let mut seen: HashSet<(u32, Path)> = HashSet::new();
    let start = Path {
        call: None,
        argument: None,
        handles: Vec::new(),
    };
    let mut pending: Vec<(u32, Path)> = root.var.map(|row| (row.0, start)).into_iter().collect();
    while let Some((row, path)) = pending.pop() {
        if !seen.insert((row, path.clone())) {
            continue;
        }
        for index in into.get(&row).into_iter().flatten() {
            let Some((sub, sup, reason, _, _)) = constraints.get(*index) else {
                continue;
            };
            let mut next = path.clone();
            // 一番外の呼び出しを残す（関数の値の呼び出しの先のラムダの本体の呼び出しは、その呼び出しの節にまとめる）
            if reason.kind == ReasonKind::CallEffect && sub.var.is_some() && next.call.is_none() {
                next.call = Some(reason.span);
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

// 制約の `sub` の固定の要素を、道の状態から種類と位置を決めて節にする。
fn leaf(
    solver: &Solver,
    sub: &IEffect,
    reason: &ReasonKind,
    reason_span: Span,
    path: &Path,
    out: &mut Vec<EffectOrigin>,
) {
    if sub.fixed.names.is_empty()
        && sub.fixed.vars.is_empty()
        && sub.fixed.failures.is_empty()
        && sub.failures.is_empty()
    {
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
