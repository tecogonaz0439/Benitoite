//! 参照の索引: 束縛 → 使う所の一覧。
//!
//! 名前解決の参照の表（名前を使う所のノード → 束縛）と段ごとの参照の表を逆にし、呼び出しの引数の
//! ラベルを足す。逆に引くのは展開の前の索引に載る名前のノードだけである。展開が作ったノード（隠れた
//! 束縛 `$1` の名前）と、展開が呼び出しのノードに足した参照（`SourceLocation.here()` の呼び出しから
//! レコードの型 `Location` への参照）は載らない。
//!
//! 引数のラベルは参照の表に載らないので、呼び出し先が括弧を剥がした後で名前の式で、その名前の束縛が
//! 関数・組み込みの関数・実装の中の関数・型クラスのメソッド・エフェクトの操作の呼び出しについて、型検査の
//! 呼び出しの計画（`CallPlan.source_to_param`）がソースの引数ごとに示す宣言の位置から、引数の束縛を決める。
//! この形で、直接の呼び出しのほか、パイプ（補った左辺は `source_to_param` に含まれない）、部分適用、
//! 型クラスのメソッド、エフェクトの操作の呼び出しのラベルも拾う。局所の束縛を呼ぶ呼び出しのラベルは、
//! 関数型の契約の名前を指すので数えない。

use std::collections::BTreeMap;

use crate::base::{BindingId, NodeId, Span};
use crate::resolve::{BindingKind, DeclSite, ResolveOutput};
use crate::typeck::TypeckOutput;

use super::index::{Enclosing, PreExpansionIndex, Role};

/// 束縛を使う所一つ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Use {
    /// 名前を持つノード（ラベルは呼び出しのノード）
    pub node: NodeId,
    /// 名前の範囲
    pub span: Span,
    pub role: Role,
    /// 使う所を囲む宣言。モジュールの頭の名前は `None`
    pub enclosing: Option<Enclosing>,
}

/// プログラム一つの参照の索引。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ReferenceIndex {
    uses: BTreeMap<BindingId, Vec<Use>>,
}

impl ReferenceIndex {
    /// 展開の前の索引・名前解決の出力・型検査の出力から作る。型検査まで進まなかったプログラムは
    /// `types` を `None` にし、ラベルを数えない。
    pub fn build(
        index: &PreExpansionIndex,
        resolved: &ResolveOutput,
        types: Option<&TypeckOutput>,
    ) -> Self {
        let mut uses: BTreeMap<BindingId, Vec<Use>> = BTreeMap::new();
        let mut add = |binding: BindingId, node: NodeId, span: Span, role: Role| {
            let role = match resolved.bindings.get(binding).map(|found| found.kind) {
                Some(BindingKind::Tester { .. }) if role == Role::Call || role == Role::Value => {
                    Role::Tester
                }
                Some(_) | None => role,
            };
            uses.entry(binding).or_default().push(Use {
                node,
                span,
                role,
                enclosing: index.enclosing(node),
            });
        };
        for (node, binding) in resolved.refs.iter() {
            let binding = *binding;
            // 宣言の自分自身への項目（`import` の宣言のノードから、それが宣言した束縛への項目）は使用に数えない
            if resolved.decls.get(node) == Some(&binding) {
                continue;
            }
            let Some(span) = index.reference_span(node) else {
                continue;
            };
            let role = index.role(node).unwrap_or(Role::Value);
            if role == Role::Import {
                continue;
            }
            add(binding, node, span, role);
        }
        for ((node, segment), binding) in index.segments() {
            // 最後の段は参照の表が持つ（構築器の名前の先頭の段のように参照の表に無いときだけここから数える）
            if index.last_segment(*node) == Some(*segment) && resolved.refs.get(*node).is_some() {
                continue;
            }
            let Some(span) = index.segment_span(*node, *segment) else {
                continue;
            };
            // 途中の段は、型・型クラス・エフェクトなら型として、ほかは名前を持つノードの使い方で数える
            let role = match index.role(*node) {
                Some(Role::Import) => continue,
                _ if resolved
                    .bindings
                    .get(*binding)
                    .is_some_and(|found| is_type(found.kind)) =>
                {
                    Role::Type
                }
                Some(
                    role @ (Role::Pattern | Role::Uses | Role::Predicate | Role::Implementation),
                ) => role,
                Some(Role::Call | Role::Value | Role::Label | Role::Tester | Role::Type) | None => {
                    Role::Value
                }
            };
            add(*binding, *node, span, role);
        }
        if let Some(types) = types {
            for call in index.calls() {
                let Some(plan) = types.call_plans.get(call.call) else {
                    continue;
                };
                let Some(params) = callee_params(index, resolved, call.callee) else {
                    continue;
                };
                for (arg, span) in &call.labels {
                    let Some(position) = usize::try_from(*arg)
                        .ok()
                        .and_then(|arg| plan.source_to_param.get(arg))
                    else {
                        continue;
                    };
                    let Some(param) = usize::try_from(*position)
                        .ok()
                        .and_then(|position| params.get(position))
                    else {
                        continue;
                    };
                    let Some(binding) = resolved.decls.get(*param) else {
                        continue;
                    };
                    add(*binding, call.call, *span, Role::Label);
                }
            }
        }
        for list in uses.values_mut() {
            list.sort_by_key(|found| {
                (
                    found.span.file,
                    found.span.start,
                    found.span.end,
                    found.role,
                )
            });
            list.dedup_by(|later, earlier| {
                later.span == earlier.span && later.role == earlier.role
            });
        }
        Self { uses }
    }

    /// 束縛 `binding` を使う所（名前の位置の順）。
    pub fn uses_of(&self, binding: BindingId) -> &[Use] {
        self.uses.get(&binding).map_or(&[], Vec::as_slice)
    }

    /// 使う所のある全ての束縛。
    pub fn bindings(&self) -> impl Iterator<Item = BindingId> + '_ {
        self.uses.keys().copied()
    }
}

// 呼び出し先の名前の束縛が関数・組み込みの関数・実装の中の関数・型クラスのメソッド・エフェクトの操作
// なら、その宣言の引数の宣言のノード。局所の束縛（関数型の引数を呼ぶ呼び出し）は `None`。
fn callee_params<'a>(
    index: &'a PreExpansionIndex,
    resolved: &ResolveOutput,
    callee: NodeId,
) -> Option<&'a [NodeId]> {
    let binding = resolved.bindings.get(*resolved.refs.get(callee)?)?;
    match binding.kind {
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Method { .. }
        | BindingKind::Op { .. } => {}
        BindingKind::Const
        | BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Field { .. }
        | BindingKind::Ctor { .. }
        | BindingKind::Tester { .. }
        | BindingKind::Trait
        | BindingKind::Effect
        | BindingKind::BuiltinEffect(_)
        | BindingKind::Module(_)
        | BindingKind::NamespaceRoot
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => return None,
    }
    let DeclSite::Node(decl) = binding.decl else {
        return None;
    };
    index.decl_params(decl)
}

// 型・型クラス・エフェクトの束縛か（修飾名の途中の段の使い方の種類を決める）。
fn is_type(kind: BindingKind) -> bool {
    match kind {
        BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
        | BindingKind::Trait
        | BindingKind::Effect
        | BindingKind::BuiltinEffect(_) => true,
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::ImplFn { .. }
        | BindingKind::Const
        | BindingKind::Field { .. }
        | BindingKind::Ctor { .. }
        | BindingKind::Tester { .. }
        | BindingKind::Method { .. }
        | BindingKind::Op { .. }
        | BindingKind::Module(_)
        | BindingKind::NamespaceRoot
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => false,
    }
}
