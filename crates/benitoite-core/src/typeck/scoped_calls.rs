//! 規則による範囲の選択と、型制約で確定した列の受理
//! （設計書 02-05「Inputs for mandatory Scope checking」）。

use super::context::{Body, reason, substitute_effect};
use super::infer::*;
use super::scope::*;
use super::solve::Solver;
use crate::base::{BindingId, NodeId, Span};
use crate::diag::internal::{FaultThread, internal_diagnostic};
use crate::diag::{DiagBuilder, DiagCode};
use crate::types::builtin::{BuiltinTypeId, RangeIndex};
use crate::types::scope::{Kind, expr::RangeExpr};
use crate::types::signature::IoShape;
use crate::types::{Scheme, TyCon};
use std::collections::BTreeMap;

struct Pending {
    head: NodeId,
    call: NodeId,
    span: Span,
    source_span: Span,
    source: ITy,
    destination: Option<ITy>,
    fallback: RangeIndex,
    kind: BuiltinTypeId,
    check: bool,
}

// 単一の対象を持つ標準操作は、期待される関数型の入力からも範囲を選ぶ。
// Scope の成功型を推論する規則と分け、操作の戻り値から所属を作らない
// （設計書 02-05「Representation of types and effects」）。
struct PendingIo {
    head: NodeId,
    binding: BindingId,
    span: Span,
    source: ITy,
    kind: BuiltinTypeId,
    position: u32,
    latent: IEffect,
}

struct PendingAt {
    head: NodeId,
    call: NodeId,
    binding: BindingId,
    span: Span,
    source: ITy,
    literal: Option<RangeIndex>,
}

/// 本体ごとの解析を一度保存し、型と診断の確定後まで保持する。
#[derive(Default)]
pub(super) struct ScopedCalls {
    input: Option<ScopeBodyInput>,
    analysis: Option<ScopeAnalysis>,
    calls: BTreeMap<NodeId, ScopeCall>,
    spans: BTreeMap<NodeId, Span>,
    ranges: BTreeMap<NodeId, Vec<RangeIndex>>,
    annotations: BTreeMap<NodeId, Vec<Span>>,
    pending: Vec<Pending>,
    pending_io: Vec<PendingIo>,
    pending_at: Vec<PendingAt>,
    accepted_at: std::collections::BTreeSet<NodeId>,
    /// 必須の判定が未知か予算の超過で Top を要求し、元の型に Top の制約を加えた射影・拡大。
    /// 制約の理由の位置（元の引数）、呼び出し、範囲付きの型の種類、Top を要求した
    /// 引数の型変数の組。At の成功型が同じ型変数へ解けたとき、その射影・拡大の拒否を
    /// At の型の不一致から E0519 へ移すために読む。
    top_required: Vec<(Span, NodeId, BuiltinTypeId, u32)>,
    /// Top の制約が Top でない元の型とぶつかった呼び出しと、その元の型の添字、保留した E0401。
    /// 受理で E0519 にし、できなければ保留した E0401 を出す。
    deferred_rejections: Vec<(NodeId, RangeIndex, crate::diag::Diagnostic)>,
    /// 受理の診断は本体の文脈の外で作るので、型付けの時点で宣言名と操作名を保存する
    /// （設計書 02-10「Displaying types」「JSON format」）。
    range_names: Vec<(RangeIndex, crate::types::RangeVariableName)>,
    /// 組み込みの範囲を引数の型から決めるため、呼び出しの引数の型と名前を
    /// 呼び出し先の型付けの前に置く。
    pub(super) active_call_args: Vec<(Option<String>, ITy)>,
    /// いま型付ける値の位置が期待している型と、その期待を置いた式の根。
    /// 範囲パラメータを持つ利用者の関数を値として使う位置では、この根の名前の式
    /// だけが期待型から範囲を一つに決める。入れ子の式へ期待型を渡すと、期待型がない位置でも
    /// 範囲を選んでしまうためである（Lean の `E_Fun`。設計書 01-06「Scoped opaque standard types」）。
    pub(super) expected_value_type: Option<(NodeId, ITy)>,
}

impl ScopedCalls {
    /// 本体の再推論で捨てる巡の保留を取り出す。次の巡へ持ち越し、誤りを黙って消さない。
    pub(super) fn take_deferred_rejections(
        &mut self,
    ) -> Vec<(NodeId, RangeIndex, crate::diag::Diagnostic)> {
        std::mem::take(&mut self.deferred_rejections)
    }

    /// 前の巡の保留を、次の巡の型付けの前に戻す。同じ呼び出しは前の巡の保留が残り、次の巡では
    /// 重ねて保留しない（食い違った添字は局所解析と At のリテラルで決まり、巡によらない）。
    pub(super) fn restore_deferred_rejections(
        &mut self,
        carried: Vec<(NodeId, RangeIndex, crate::diag::Diagnostic)>,
    ) {
        for entry in carried {
            if !self
                .deferred_rejections
                .iter()
                .any(|(node, _, _)| *node == entry.0)
            {
                self.deferred_rejections.push(entry);
            }
        }
    }

    pub(super) fn pending_count(&self) -> usize {
        self.pending
            .len()
            .saturating_add(self.pending_io.len())
            .saturating_add(self.pending_at.len())
    }

    /// 範囲の既定値を決める対象の、範囲引数の型の番号（`resolve_selected` の既定値）。
    ///
    /// 合流の出どころの核を単一化するときに、範囲の変数だけを共有させるために使う。
    pub(super) fn pending_source_vars(&self, solver: &Solver) -> Vec<u32> {
        self.pending
            .iter()
            .map(|pending| &pending.source)
            .chain(self.pending_at.iter().map(|pending| &pending.source))
            .filter_map(|source| match solver.zonk(source) {
                ITy::Var(variable) => Some(variable.0),
                ITy::Con(..)
                | ITy::Fn(_)
                | ITy::Param(_)
                | ITy::App(..)
                | ITy::Rigid { .. }
                | ITy::Refined(_)
                | ITy::Error => None,
            })
            .collect()
    }

    /// 注釈のない検査の成功型と、パターンがリテラルでない `At` の成功型の型変数ごとに、
    /// 範囲付きの型の種類を返す。
    ///
    /// 合流の出どころで同じ位置にある閉じた範囲（`Top` を含む）の型を、範囲の既定値の選択
    /// より先にこれらの変数へ結ぶ候補にする。パターンがリテラルの `At` は、その添字を
    /// 上書きしないので含めない。
    pub(super) fn pending_range_vars(&self, solver: &Solver) -> BTreeMap<u32, BuiltinTypeId> {
        let mut vars = BTreeMap::new();
        for pending in self.pending.iter().filter(|pending| pending.check) {
            if let ITy::Var(variable) = solver.zonk(&pending.source) {
                vars.entry(variable.0).or_insert(pending.kind);
            }
        }
        for pending in self
            .pending_at
            .iter()
            .filter(|pending| pending.literal.is_none())
        {
            if let ITy::Var(variable) = solver.zonk(&pending.source) {
                vars.entry(variable.0).or_insert(BuiltinTypeId::PATH_IN);
            }
        }
        vars
    }
}

fn limits() -> ScopeLimits {
    DEFAULT_SCOPE_LIMITS
}

impl Body<'_, '_> {
    pub(super) fn prepare_scope(&mut self, binding: BindingId) {
        let Some(input) = self
            .decls
            .out
            .scope_inputs
            .lookup(binding)
            .filter(|body| body.contains_rules() && !body.has_diagnosed_input())
            .cloned()
        else {
            return;
        };
        let analysis = input.analyze_pending_with_limits(limits());
        let calls = if analysis.input.stopped.is_some() {
            input.rule_calls()
        } else {
            analysis.input.calls.clone()
        };
        self.scoped_calls.calls = calls.into_iter().map(|call| (call.node, call)).collect();
        self.scoped_calls.input = Some(input);
        self.scoped_calls.analysis = Some(analysis);
    }

    /// 初期の列には宣言した個数の Top を置き、直接の規則では選択値を保存する。
    /// 単一対象の操作の列は、期待される入力型も用いて制約の解決時に確定する。
    pub(super) fn signature_at_call(
        &mut self,
        head: NodeId,
        span: Span,
        binding: BindingId,
    ) -> Option<Scheme> {
        let signature = self
            .decls
            .out
            .range_signatures
            .get(binding)
            .cloned()
            .unwrap_or_default();
        let user = self
            .decls
            .resolved
            .bindings
            .get(binding)
            .is_some_and(|info| {
                self.decls.modules.get(info.module).is_some_and(|module| {
                    matches!(
                        module.kind,
                        crate::modules::ModuleKind::Entry
                            | crate::modules::ModuleKind::User
                            | crate::modules::ModuleKind::Package
                    )
                })
            });
        if signature.range_count() > 0 && user {
            // メソッドと操作を値として使う位置では、範囲を一つの閉じた列に決める。
            // 期待型や後の制約から決める経路はまだ無いので、組み込みの操作の値を
            // 関数値として使うときと同じく Top を使う。値は範囲について単相であり、
            // 範囲変数を値の型へ残さない（設計書 01-06「Scoped opaque standard types」）。
            // 直接の呼び出しの頭では、引数の型が揃ってから呼び出しごとに具体化する。
            // 頭の式の中にある入れ子の呼び出しの引数は、この呼び出しの直接の頭では
            // ないので値の位置である。
            let kind = self
                .decls
                .resolved
                .bindings
                .get(binding)
                .map(|info| info.kind);
            let value = self.active_scope_head != Some(head)
                && kind.is_some_and(|kind| {
                    matches!(
                        kind,
                        crate::resolve::BindingKind::Method { .. }
                            | crate::resolve::BindingKind::Op { .. }
                            | crate::resolve::BindingKind::Fn
                            | crate::resolve::BindingKind::ImplFn { .. }
                    )
                });
            if value {
                let scheme = self.decls.out.decl_types.get(binding)?.clone();
                if matches!(
                    kind,
                    Some(
                        crate::resolve::BindingKind::Method { .. }
                            | crate::resolve::BindingKind::Op { .. }
                    )
                ) {
                    let top = vec![RangeIndex::TOP; signature.range_count()];
                    // 値の範囲の列も、組み込みの値の参照と同じく名前の式を鍵にして
                    // 残し、中間表現を作る段が同じ表から読めるようにする。
                    self.decls.out.call_ranges.insert(head, top.clone());
                    return signature.instantiate_indices_user(&scheme, &top, &signature.kinds);
                }
                // 利用者の関数の値は、値にする位置の期待型から範囲を一つに決める。
                // 期待型が範囲を決めない（Top を含む）なら、Top で広げずに断る
                // （Lean の `E_Fun`。設計書 01-06「Scoped opaque standard types」、
                // 02-10「Internal representation of diagnostics」の `undeterminedRange`）。
                let caller = caller_range_kinds(self);
                let indices = self
                    .scoped_calls
                    .expected_value_type
                    .as_ref()
                    .filter(|(root, _)| *root == head)
                    .map_or(ValueRanges::Undetermined, |(_, expected)| {
                        function_value_ranges(&scheme, &signature, expected, &caller)
                    });
                let indices = match indices {
                    ValueRanges::Ready(indices) => indices,
                    failure @ (ValueRanges::Undetermined | ValueRanges::Rejected) => {
                        let effect = self.decls.resolved.bindings.get(binding).map_or_else(
                            || super::text::OPERATION.into(),
                            |binding| binding.name.clone(),
                        );
                        // 期待型が範囲を決めないことと、決めた範囲が宣言と合わないことを分けて示す。
                        self.diagnostic(if failure == ValueRanges::Undetermined {
                            super::text::scope_undetermined_diagnostic(
                                &effect,
                                span,
                                super::text::ScopeUndetermined::FunctionValue,
                            )
                        } else {
                            super::text::scope_admission_diagnostic(&effect, span)
                        });
                        return None;
                    }
                };
                self.decls.out.call_ranges.insert(head, indices.clone());
                let Some(opened) = signature.instantiate_indices_user(&scheme, &indices, &caller)
                else {
                    // 候補の種類は `admits_indices` で確かめてあるので、ここへは
                    // 届かない。届いた場合も型を開いたまま返さず、範囲の誤りにする。
                    let effect = self.decls.resolved.bindings.get(binding).map_or_else(
                        || super::text::OPERATION.into(),
                        |binding| binding.name.clone(),
                    );
                    self.diagnostic(super::text::scope_admission_diagnostic(&effect, span));
                    return None;
                };
                return Some(opened);
            }
            // 呼び出しの引数の型が揃ってから、呼び出しごとの範囲へ具体化する。
            return self.decls.out.decl_types.get(binding).cloned();
        }
        if self
            .active_scope_call
            .and_then(|node| self.scoped_calls.calls.get(&node))
            .is_some_and(|call| {
                call.binding == binding && call.declaration == ScopeDeclaration::CheckPathAt
            })
        {
            // At の結果は、型の制約が揃ってから一度だけ具体化する
            // （Lean AtCallAdmissible.text、設計書 03-06「Scope」）。
            return self.signature_at_top(binding);
        }
        let mut ranges = vec![RangeExpr::TOP; signature.range_count()];
        if let Some(call) = self
            .active_scope_call
            .and_then(|node| self.scoped_calls.calls.get(&node))
            && call.binding == binding
            && let Some(analysis) = &self.scoped_calls.analysis
        {
            if analysis.required_ranges(call).is_ok_and(|states| {
                states
                    .iter()
                    .flatten()
                    .any(|required| matches!(required, ScopeRequired::PendingIndex(_)))
            }) {
                return self.decls.out.decl_types.get(binding).cloned();
            }
            match analysis.selected_ranges(call) {
                Ok(selected) => {
                    for (slot, range) in ranges.iter_mut().zip(selected) {
                        let Some(range) = range.range() else {
                            // 範囲変数の添字は scope_shape の制約解決まで保ち、閉じた範囲へ
                            // 落とさない（Lean AtCallAdmissibleR）。
                            return self.decls.out.decl_types.get(binding).cloned();
                        };
                        *slot = range.clone();
                    }
                }
                Err(_) => {
                    self.diagnostic(internal_diagnostic(
                        "check",
                        "scope input stopped before range selection",
                        None,
                        FaultThread::Stage,
                    ));
                    return None;
                }
            }
        }
        // 範囲パラメータを持つ関数の本体の中の節では、外の宣言の範囲変数と節の剛な
        // 範囲の変数の両方が文脈にある。節の範囲変数を含む呼び出しも開いた列で扱う。
        let caller_has_ranges = self
            .owner
            .and_then(|node| self.decls.resolved.decls.get(node).copied())
            .and_then(|binding| self.decls.out.range_signatures.get(binding))
            .is_some_and(|signature| signature.range_count() > 0)
            || self.clauses.iter().any(|clause| clause.rigid_ranges);
        let scheme_for_ranges = self.decls.out.decl_types.get(binding)?;
        // 純粋な射影・拡大の元が範囲変数や閉じた狭い範囲を持たない（Top か、まだ解けていない）
        // なら、開いた列を選ばず、範囲パラメータのない文脈と同じ閉じた列で型付ける。開いた列の
        // 選び方は単一対象の IO の形にだけあり、純粋な規則は必ず断るためである。Lean の受理も、
        // Top の契約の射影・拡大をこの文脈で受理する（設計書 02-05「Inputs for mandatory Scope checking」）。
        let open = caller_has_ranges
            && ranges.contains(&RangeExpr::TOP)
            && !self.pure_rule_without_source_range(binding);
        let indices = match if open {
            symbolic_ranges(
                &signature,
                &ranges,
                scheme_for_ranges,
                &self.scoped_calls.active_call_args,
            )
        } else if ranges.contains(&RangeExpr::TOP) || signature.admits(&ranges) {
            SymbolicRanges::Ready(ranges.iter().cloned().map(RangeIndex::fixed_expr).collect())
        } else {
            SymbolicRanges::Rejected
        } {
            SymbolicRanges::Ready(indices) => indices,
            // 対象の引数の式の型がまだ解けていない。範囲は引数の型から一度だけ選び
            // 結果型や宣言した効果から逆算しない。ここでは型を返し、
            // `scope_shape` の `PendingIo` が引数の型の確定後に範囲を選ぶ。
            SymbolicRanges::Deferred => {
                return self.decls.out.decl_types.get(binding).cloned();
            }
            SymbolicRanges::Rejected => {
                let effect = self.decls.resolved.bindings.get(binding).map_or_else(
                    || super::text::OPERATION.into(),
                    |binding| binding.name.clone(),
                );
                let mismatch = super::text::scope_admission_diagnostic(&effect, span);
                // 純粋な射影・拡大の必須の判定が由来の未知か予算の超過で Top を要求し、元が
                // 範囲変数の型（節の引数など）なら、範囲の許容の誤りでなく受理と同じ E0519 にする
                // （設計書 02-10「Internal representation of diagnostics」）。
                if let Some((call, narrow)) = self.open_rule_rejection(binding) {
                    self.scoped_calls.spans.insert(call, span);
                    self.defer_scope_rejection(call, narrow, mismatch);
                } else {
                    self.diagnostic(mismatch);
                }
                return None;
            }
        };
        self.decls.out.call_ranges.insert(head, indices.clone());
        if signature.range_count() == 0 {
            return self.signature_at_top(binding);
        }
        let scheme = self.decls.out.decl_types.get(binding)?;
        let operation = self
            .decls
            .resolved
            .bindings
            .get(binding)
            .is_some_and(|b| matches!(b.kind, crate::resolve::BindingKind::Op { .. }));
        if open {
            let mut scheme = instantiate_open(scheme, &indices);
            if let crate::types::signature::IoShape::Single { position, .. } = signature.shape
                && let Some(crate::types::Ty::Con(_, _, index)) = usize::try_from(position)
                    .ok()
                    .and_then(|position| scheme.params.get_mut(position))
                && let Some(open) = indices.first()
            {
                *index = open.clone();
            }
            let effect = self.decls.resolved.bindings.get(binding).map_or_else(
                || super::text::OPERATION.into(),
                |binding| binding.name.clone(),
            );
            // ラムダの中では、外側の定義の効果ではなく、そのラムダが宣言した
            // 潜在エフェクトと比べる。宣言は本体の検査より後に決まるので、
            // ここでは決まった時点で比べる検査として積む。
            if let Some(lambda) = self.lambda_stack.last().copied() {
                self.pending_lambda_opens
                    .push(super::context::PendingLambdaOpen {
                        lambda,
                        callee: scheme.effects.clone(),
                        effect_name: effect,
                        span,
                    });
            } else if !open_effects_covered_at(
                &self.scheme.effects,
                &scheme.effects,
                self.solver.clause_context(),
            ) {
                self.diagnostic(super::text::scope_admission_diagnostic(&effect, span));
                return None;
            }
            return Some(scheme);
        }
        signature.instantiate(scheme, &ranges, operation)
    }

    /// 添字を型変数として公開せず、対象の不透明型だけを一時的な型変数にする。
    /// 単一対象の操作では、入力と同じ範囲の潜在効果も解決まで保留する。
    pub(super) fn scope_shape(
        &mut self,
        head: NodeId,
        span: Span,
        binding: BindingId,
        mut params: Vec<ITy>,
        mut ret: ITy,
        effect: IEffect,
    ) -> (Vec<ITy>, ITy, IEffect) {
        if let Some(IoShape::Single { kind, position }) = self
            .decls
            .out
            .range_signatures
            .get(binding)
            .map(|signature| signature.shape)
        {
            let target = usize::try_from(position)
                .ok()
                .and_then(|position| params.get_mut(position));
            if let Some(target @ ITy::Con(_, _, _)) = target {
                let value_kind = match target {
                    ITy::Con(TyCon::Builtin(id), args, _) if args.is_empty() => {
                        (id.value_kind() == Some(kind)).then_some(*id)
                    }
                    // 外側の `if let` が `Con` に限っているのでここへは届かないが、
                    // 届いた場合も範囲付きの値の型は基で決まる。
                    ITy::Refined(rf) => match &rf.base {
                        ITy::Con(TyCon::Builtin(id), args, _) if args.is_empty() => {
                            (id.value_kind() == Some(kind)).then_some(*id)
                        }
                        ITy::Var(_)
                        | ITy::Con(..)
                        | ITy::Fn(_)
                        | ITy::Param(_)
                        | ITy::App(..)
                        | ITy::Rigid { .. }
                        | ITy::Error
                        | ITy::Refined(_) => None,
                    },
                    ITy::Var(_)
                    | ITy::Con(..)
                    | ITy::Fn(_)
                    | ITy::Param(_)
                    | ITy::App(..)
                    | ITy::Rigid { .. }
                    | ITy::Error => None,
                };
                if let Some(kind) = value_kind {
                    let source = self.fresh_ty();
                    let latent = self.fresh_effect();
                    *target = source.clone();
                    self.scoped_calls.pending_io.push(PendingIo {
                        head,
                        binding,
                        span,
                        source,
                        kind,
                        position,
                        latent: latent.clone(),
                    });
                    return (params, ret, latent);
                }
            }
            self.diagnostic(internal_diagnostic(
                "check",
                "single-target operation had no certified target parameter",
                None,
                FaultThread::Stage,
            ));
            return (params, ret, effect);
        }
        let Some(call) = self
            .active_scope_call
            .and_then(|node| self.scoped_calls.calls.get(&node))
            .cloned()
            .filter(|call| call.binding == binding)
        else {
            return (params, ret, effect);
        };
        if call.declaration == ScopeDeclaration::CheckPathAt {
            return self.at_shape(head, span, &call, params, ret, effect);
        }
        let kind = match call.declaration {
            ScopeDeclaration::CheckPath
            | ScopeDeclaration::CheckPathAt
            | ScopeDeclaration::PathValue
            | ScopeDeclaration::WidenPath => BuiltinTypeId::PATH_IN,
            ScopeDeclaration::CheckRequest
            | ScopeDeclaration::RequestValue
            | ScopeDeclaration::WidenRequest => BuiltinTypeId::REQUEST_IN,
        };
        let source = self.fresh_ty();
        let destination = matches!(
            call.declaration,
            ScopeDeclaration::WidenPath | ScopeDeclaration::WidenRequest
        )
        .then(|| self.fresh_ty());
        match call.declaration {
            ScopeDeclaration::CheckPath
            | ScopeDeclaration::CheckPathAt
            | ScopeDeclaration::CheckRequest => {
                if let ITy::Con(_, args, _) = &mut ret {
                    for arg in args {
                        if matches!(arg, ITy::Con(TyCon::Builtin(id), _, _) if *id == kind) {
                            *arg = source.clone();
                        }
                    }
                }
            }
            ScopeDeclaration::PathValue
            | ScopeDeclaration::RequestValue
            | ScopeDeclaration::WidenPath
            | ScopeDeclaration::WidenRequest => {
                if let Some(param) = params.first_mut() {
                    *param = source.clone();
                }
                if let Some(destination) = &destination {
                    ret = destination.clone();
                }
            }
        }
        let fallback = self
            .decls
            .out
            .call_ranges
            .get(head)
            .and_then(|ranges| ranges.first())
            .cloned()
            .unwrap_or(RangeIndex::TOP);
        let check = matches!(
            call.declaration,
            ScopeDeclaration::CheckPath | ScopeDeclaration::CheckRequest
        );
        self.scoped_calls.spans.insert(call.node, span);
        let source_span = call
            .contract_to_source
            .first()
            .and_then(|source| match source {
                ScopeArgumentSource::Explicit(index) => call.argument_preorders.get(*index),
                ScopeArgumentSource::PipeLeft(_) => None,
            })
            .and_then(|preorder| {
                self.scoped_calls.analysis.as_ref().and_then(|analysis| {
                    analysis
                        .input
                        .occurrences
                        .binary_search_by_key(preorder, |occurrence| occurrence.preorder)
                        .ok()
                        .and_then(|index| analysis.input.occurrences.get(index))
                })
            })
            .map_or(span, |occurrence| occurrence.span);
        self.scoped_calls.pending.push(Pending {
            head,
            call: call.node,
            span,
            source_span,
            source,
            destination,
            fallback,
            kind,
            check,
        });
        (params, ret, effect)
    }

    #[inline(never)]
    fn at_shape(
        &mut self,
        head: NodeId,
        span: Span,
        call: &ScopeCall,
        params: Vec<ITy>,
        mut ret: ITy,
        effect: IEffect,
    ) -> (Vec<ITy>, ITy, IEffect) {
        let literal = match at_literal(self.scoped_calls.analysis.as_ref(), call) {
            Ok(literal) => literal,
            Err(AtLiteralError::InvalidPattern) => {
                self.diagnostic(super::scope::at_pattern_diagnostic(span));
                return (params, ITy::Error, effect);
            }
            Err(AtLiteralError::MissingInput) => {
                self.diagnostic(at_scope_error(span));
                return (params, ITy::Error, effect);
            }
        };
        let source = self.fresh_ty();
        let ITy::Con(TyCon::Adt(id), args, _) = &mut ret else {
            self.diagnostic(at_signature_error());
            return (params, ITy::Error, effect);
        };
        if Some(*id) != self.decls.resolved.stdlib("Benitoite.Result.Result") || args.len() != 2 {
            self.diagnostic(at_signature_error());
            return (params, ITy::Error, effect);
        }
        let Some(success) = args.first_mut().filter(|ty| matches!(ty, ITy::Con(TyCon::Builtin(BuiltinTypeId::PATH_IN), args, _) if args.is_empty())) else {
            self.diagnostic(at_signature_error());
            return (params, ITy::Error, effect);
        };
        *success = source.clone();
        self.scoped_calls.pending_at.push(PendingAt {
            head,
            call: call.node,
            binding: call.binding,
            span,
            source,
            literal,
        });
        (params, ret, effect)
    }

    /// Top を要求した射影・拡大の元の型が、Top でない型とぶつかった失敗なら、その呼び出しと
    /// 食い違った元の型の添字を返す。ぶつかる相手の制約（Top の制約か引数の流れ込み）の
    /// どちらで報告されても、理由の位置と型の組で照合する。
    pub(super) fn scope_top_failure(
        &self,
        solver: &Solver,
        expected: &ITy,
        found: &ITy,
        r: &Reason,
    ) -> Option<(NodeId, RangeIndex)> {
        if r.kind != (ReasonKind::CallArg { index: 1 }) {
            return None;
        }
        let &(_, call, kind, _) = self
            .scoped_calls
            .top_required
            .iter()
            .find(|(span, _, _, _)| *span == r.span)?;
        let expected = candidate_index(solver, expected, kind);
        let found = candidate_index(solver, found, kind);
        match (expected, found) {
            (Some(expected), Some(found)) => {
                match (expected == RangeIndex::TOP, found == RangeIndex::TOP) {
                    (true, false) => Some((call, found)),
                    (false, true) => Some((call, expected)),
                    (true, true) | (false, false) => None,
                }
            }
            // At の成功型がまだ変数のときも、選んだリテラルの添字を射影・拡大の
            // 拒否として保留する。
            (Some(expected), None) if expected != RangeIndex::TOP => Some((call, expected)),
            (None, Some(found)) if found != RangeIndex::TOP => Some((call, found)),
            (Some(_), None) | (None, Some(_)) | (None, None) => None,
        }
    }

    /// 今の呼び出しが純粋な射影・拡大で、元の引数の型が Top でない範囲（範囲変数や閉じた狭い
    /// 範囲）を持たないか。元が Top か、型がまだ解けていなければ真である。
    fn pure_rule_without_source_range(&self, binding: BindingId) -> bool {
        let Some(call) = self
            .active_scope_call
            .and_then(|node| self.scoped_calls.calls.get(&node))
            .filter(|call| call.binding == binding)
        else {
            return false;
        };
        let kind = match call.declaration {
            ScopeDeclaration::PathValue | ScopeDeclaration::WidenPath => BuiltinTypeId::PATH_IN,
            ScopeDeclaration::RequestValue | ScopeDeclaration::WidenRequest => {
                BuiltinTypeId::REQUEST_IN
            }
            ScopeDeclaration::CheckPath
            | ScopeDeclaration::CheckPathAt
            | ScopeDeclaration::CheckRequest => return false,
        };
        let Some(kind) = kind.value_kind() else {
            return false;
        };
        self.scoped_calls
            .active_call_args
            .first()
            .and_then(|(_, argument)| concrete_range_index(argument, kind))
            .is_none_or(|index| index == RangeIndex::TOP)
    }

    /// 範囲パラメータの文脈で開いた列を選べなかった純粋な射影・拡大のうち、必須の判定が
    /// 由来の未知か予算の超過で Top を要求し、元の引数の型が Top でない範囲を持つものなら、
    /// その呼び出しと元の型の添字を返す。Lean はこの位置を必須の判定で `unknownSource`
    /// （超過なら `budgetExceeded`）として拒否する。
    fn open_rule_rejection(&self, binding: BindingId) -> Option<(NodeId, RangeIndex)> {
        let call = self
            .active_scope_call
            .and_then(|node| self.scoped_calls.calls.get(&node))
            .filter(|call| call.binding == binding)?;
        let kind = match call.declaration {
            ScopeDeclaration::PathValue | ScopeDeclaration::WidenPath => BuiltinTypeId::PATH_IN,
            ScopeDeclaration::RequestValue | ScopeDeclaration::WidenRequest => {
                BuiltinTypeId::REQUEST_IN
            }
            ScopeDeclaration::CheckPath
            | ScopeDeclaration::CheckPathAt
            | ScopeDeclaration::CheckRequest => return None,
        }
        .value_kind()?;
        let top = self
            .scoped_calls
            .analysis
            .as_ref()?
            .required_ranges(call)
            .ok()?
            .iter()
            .flatten()
            .any(|required| matches!(required, ScopeRequired::Unknown | ScopeRequired::Exceeded));
        if !top {
            return None;
        }
        let (_, argument) = self.scoped_calls.active_call_args.first()?;
        let index = concrete_range_index(argument, kind)?;
        (index != RangeIndex::TOP).then_some((call.node, index))
    }

    /// 型付けの後も宣言の名前を引けるよう、範囲変数の名前を記録する（設計書 02-10「Displaying types」）。
    pub(super) fn remember_range_names(&mut self, indices: &[RangeIndex]) {
        for index in indices {
            if (index.variable().is_some() || index.clause_variable().is_some())
                && !self
                    .scoped_calls
                    .range_names
                    .iter()
                    .any(|(known, _)| known == index)
            {
                let shown = self.diagnostic_scope_variable(index);
                self.scoped_calls.range_names.push((index.clone(), shown));
            }
        }
    }

    /// 呼び出しの拒否を、型の不一致の診断とともに保留する。同じ呼び出しは一度だけ保留する。
    pub(super) fn defer_scope_rejection(
        &mut self,
        call: NodeId,
        narrow: RangeIndex,
        mismatch: crate::diag::Diagnostic,
    ) {
        if !self
            .scoped_calls
            .deferred_rejections
            .iter()
            .any(|(node, _, _)| *node == call)
        {
            self.remember_range_names(std::slice::from_ref(&narrow));
            self.scoped_calls
                .deferred_rejections
                .push((call, narrow, mismatch));
        }
    }

    pub(super) fn finish_scope(&mut self) {
        if self.scoped_calls.analysis.is_some() {
            self.decls
                .scope_analyses
                .push(std::mem::take(&mut self.scoped_calls));
        }
    }
}

mod text {
    pub(super) const AT_SIGNATURE: &str =
        "Scope.checkPathInAt has an inconsistent signature or unresolved index";
    pub(super) const PATH: &str = "path";
    pub(super) const ABSOLUTE_PATH: &str = "absolute path";
}

#[cold]
#[inline(never)]
fn at_signature_error() -> crate::diag::Diagnostic {
    internal_diagnostic("check", text::AT_SIGNATURE, None, FaultThread::Stage)
}

#[cold]
#[inline(never)]
fn at_scope_error(span: Span) -> crate::diag::Diagnostic {
    DiagBuilder::new(DiagCode::E0520)
        .arg("name", ScopeDeclaration::CheckPathAt.name())
        .arg("expectedScopeKind", text::PATH)
        .primary(span)
        .build()
}

#[cold]
#[inline(never)]
fn legacy_path_scope_error(span: Span) -> crate::diag::Diagnostic {
    // 起点付きと secrets の上限は At なら受ける。符号は変えず、案内だけを足す
    // （設計書 03-06「Scope」）。
    DiagBuilder::new(DiagCode::E0520)
        .arg("name", ScopeDeclaration::CheckPath.name())
        .arg("expectedScopeKind", text::ABSOLUTE_PATH)
        .primary(span)
        .help("at")
        .build()
}

enum AtLiteralError {
    InvalidPattern,
    MissingInput,
}

fn at_literal(
    analysis: Option<&ScopeAnalysis>,
    call: &ScopeCall,
) -> Result<Option<RangeIndex>, AtLiteralError> {
    let analysis = analysis.ok_or(AtLiteralError::MissingInput)?;
    // 元の文字列が全状態で同じと認定できるときだけ、静的な pattern とする。
    // 未知の文字列は AtCallAdmissible.text が許す期待型の添字を使う。
    let mut patterns = analysis
        .calls
        .iter()
        .filter(|facts| facts.key.surface_preorder == call.preorder)
        .map(|facts| match facts.arguments.get(1) {
            Some(ScopeArgument::String(text)) => {
                crate::types::scope::text::parse_pattern_text(Kind::Path, text)
                    .map(RangeIndex::fixed_expr)
                    .map(Some)
                    .ok_or(AtLiteralError::InvalidPattern)
            }
            _ => Ok(None),
        });
    let first = patterns.next().ok_or(AtLiteralError::MissingInput)??;
    for pattern in patterns {
        if pattern? != first {
            return Ok(None);
        }
    }
    Ok(first)
}

/// 契約の位置 0 がパイプの左辺である呼び出しの、左辺の式の位置。
fn pipe_left_span(ctx: &Body<'_, '_>, call: NodeId) -> Option<Span> {
    let Some(ScopeArgumentSource::PipeLeft(node)) = ctx
        .scoped_calls
        .calls
        .get(&call)
        .and_then(|call| call.contract_to_source.first())
    else {
        return None;
    };
    ctx.scoped_calls.analysis.as_ref().and_then(|analysis| {
        analysis
            .input
            .occurrences
            .iter()
            .find(|occurrence| occurrence.origin == ScopeOrigin::Expression(*node))
            .map(|occurrence| occurrence.span)
    })
}

#[inline(never)]
fn resolve_at(
    ctx: &mut Body<'_, '_>,
    solver: &Solver,
    final_pass: bool,
    can_default: impl Fn(&ITy) -> bool,
) -> Vec<Constraint> {
    let mut constraints = Vec::new();
    let mut waiting = Vec::new();
    for pending in std::mem::take(&mut ctx.scoped_calls.pending_at) {
        let expected = candidate_index(solver, &pending.source, BuiltinTypeId::PATH_IN);
        // 射影・拡大が由来の未知で求めた Top は、書いた注釈の添字ではない。
        // リテラルのパターンがあるときは、その Top でパターンの添字を置き換えず、
        // 射影・拡大の拒否として E0519 を保留する。宣言した型（引数・戻り値・
        // 束縛の注釈・関数型の中）から来た Top は、位置によらず期待型として採る。
        let projection_top = if expected == Some(RangeIndex::TOP)
            && pending.literal.is_some()
            && solver.scope_annotation(&pending.source).is_none()
        {
            let source_provenance = if let ITy::Var(variable) = &pending.source {
                Some(solver.provenance_root(variable.0))
            } else {
                None
            };
            ctx.scoped_calls
                .top_required
                .iter()
                .find(|(span, call, kind, variable)| {
                    *kind == BuiltinTypeId::PATH_IN
                        && *call != pending.call
                        && span.file == pending.span.file
                        && source_provenance
                            .is_some_and(|source| solver.provenance_root(*variable) == source)
                })
                .copied()
        } else {
            None
        };
        let expected = if projection_top.is_some() {
            None
        } else {
            expected
        };
        // 注釈の添字は、リテラルのパターンより先に選ぶ（Lean AtCallAdmissible）。
        // 期待型がまだ解けないうちは最後の巡まで待ち、注釈が後から届く形も同じ巡で読む。
        if expected.is_none()
            && (!final_pass || pending.literal.is_none() && !can_default(&pending.source))
        {
            waiting.push(pending);
            continue;
        }
        let index = expected.or(pending.literal).unwrap_or(RangeIndex::TOP);
        // 範囲の種類と番号を、閉じた添字も開いた添字も同じ署名で検査する
        // （Lean AtCallAdmissible / AtCallAdmissibleR）。効果からは逆算しない。
        let Some(signature) = ctx.decls.out.range_signatures.get(pending.binding) else {
            ctx.diagnostic(at_signature_error());
            continue;
        };
        if !signature.admits_indices(std::slice::from_ref(&index), &caller_range_kinds(ctx)) {
            ctx.diagnostic(at_scope_error(pending.span));
            continue;
        }
        let rejection_reason = projection_top.map_or_else(
            || reason(pending.span, ReasonKind::ScopeResult),
            |(span, _, _, _)| reason(span, ReasonKind::CallArg { index: 1 }),
        );
        constraints.push(Constraint::Equal {
            expected: opaque_index(BuiltinTypeId::PATH_IN, index.clone()),
            found: pending.source,
            reason: rejection_reason,
        });
        ctx.remember_range_names(std::slice::from_ref(&index));
        if let Some(analysis) = &mut ctx.scoped_calls.analysis {
            analysis.select_index(pending.call, index.clone());
        }
        ctx.decls.out.call_ranges.insert(pending.head, vec![index]);
        ctx.scoped_calls.accepted_at.insert(pending.call);
    }
    ctx.scoped_calls.pending_at = waiting;
    constraints
}

fn fixed_index(index: &RangeIndex) -> Result<Option<RangeExpr>, ()> {
    index.range().cloned().map(Some).ok_or(())
}

#[cold]
#[inline(never)]
fn fixed_range_error() -> crate::diag::Diagnostic {
    internal_diagnostic(
        "check",
        super::text::FIXED_SCOPE_REQUIRED,
        None,
        FaultThread::Stage,
    )
}

fn candidate(solver: &Solver, ty: &ITy, kind: BuiltinTypeId) -> Result<Option<RangeExpr>, ()> {
    match solver.zonk(ty) {
        ITy::Con(TyCon::Builtin(id), args, ix) if id == kind && args.is_empty() => fixed_index(&ix),
        // 範囲付きの値の型は基で決まる。
        ITy::Refined(rf) => candidate(solver, &rf.base, kind),
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => Ok(None),
    }
}

fn candidate_index(solver: &Solver, ty: &ITy, kind: BuiltinTypeId) -> Option<RangeIndex> {
    match solver.zonk(ty) {
        ITy::Con(TyCon::Builtin(id), args, ix) if id == kind && args.is_empty() => Some(ix.clone()),
        ITy::Refined(rf) => candidate_index(solver, &rf.base, kind),
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => None,
    }
}

fn opaque_index(kind: BuiltinTypeId, index: RangeIndex) -> ITy {
    ITy::Con(TyCon::Builtin(kind), Vec::new(), index)
}

fn opaque(kind: BuiltinTypeId, range: RangeExpr) -> ITy {
    ITy::Con(
        TyCon::Builtin(kind),
        Vec::new(),
        RangeIndex::fixed_expr(range),
    )
}

/// 呼び出しと注釈の制約を使い切ってから、未指定の元範囲には規則の選択を使う。
pub(super) fn resolve(
    ctx: &mut Body<'_, '_>,
    solver: &Solver,
    final_pass: bool,
) -> Vec<Constraint> {
    resolve_selected(ctx, solver, final_pass, None)
}

/// 節に関係しない検査の既定値を早めず、保護本体の IO 入力に必要な分だけ確定する。
pub(super) fn resolve_handler_body(ctx: &mut Body<'_, '_>, solver: &Solver) -> Vec<Constraint> {
    let Some(handler) = ctx.pending_handlers.front() else {
        return Vec::new();
    };
    let inputs = solver.effect_inputs(handler.body_effect());
    let nodes: std::collections::BTreeSet<_> = ctx
        .scoped_calls
        .pending_io
        .iter()
        .filter(|pending| {
            pending
                .latent
                .var
                .is_some_and(|row| inputs.contains(&row.0))
        })
        .map(|pending| pending.head)
        .collect();
    let sources = ctx
        .scoped_calls
        .pending_io
        .iter()
        .filter(|pending| nodes.contains(&pending.head))
        .filter_map(|pending| match solver.zonk(&pending.source) {
            ITy::Var(variable) => Some(variable.0),
            // 呼び出しの元の型は基で決まる。
            ITy::Refined(rf) => match &rf.base {
                ITy::Var(variable) => Some(variable.0),
                ITy::Con(..)
                | ITy::Fn(_)
                | ITy::Param(_)
                | ITy::App(..)
                | ITy::Rigid { .. }
                | ITy::Error
                | ITy::Refined(_) => None,
            },
            ITy::Con(..)
            | ITy::Fn(_)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error => None,
        })
        .collect();
    resolve_selected(ctx, solver, true, Some((&nodes, &sources)))
}

fn resolve_selected(
    ctx: &mut Body<'_, '_>,
    solver: &Solver,
    final_pass: bool,
    selected: Option<(
        &std::collections::BTreeSet<NodeId>,
        &std::collections::BTreeSet<u32>,
    )>,
) -> Vec<Constraint> {
    let can_default = |source: &ITy| {
        selected.is_none_or(|(_, sources)| {
        matches!(solver.zonk(source), ITy::Var(variable) if sources.contains(&variable.0))
    })
    };
    let mut constraints = resolve_at(ctx, solver, final_pass, can_default);
    for pending in &ctx.scoped_calls.pending {
        // At の選択後に読み直す。未確定の添字を未知の由来や Top に落とさない。
        let requires_top = !pending.check
            && ctx
                .scoped_calls
                .calls
                .get(&pending.call)
                .zip(ctx.scoped_calls.analysis.as_ref())
                .is_some_and(|(call, analysis)| {
                    analysis.required_ranges(call).is_ok_and(|states| {
                        states.iter().flatten().any(|requirement| {
                            matches!(
                                requirement,
                                ScopeRequired::Unknown | ScopeRequired::Exceeded
                            )
                        })
                    })
                });
        if requires_top && let ITy::Var(variable) = solver.zonk(&pending.source) {
            ctx.scoped_calls.top_required.push((
                pending.source_span,
                pending.call,
                pending.kind,
                variable.0,
            ));
            // パイプの左辺は、引数の流れ込みの制約の位置が左辺の式になる。
            if let Some(span) = pipe_left_span(ctx, pending.call) {
                ctx.scoped_calls
                    .top_required
                    .push((span, pending.call, pending.kind, variable.0));
            }
            constraints.push(Constraint::Equal {
                expected: opaque(pending.kind, RangeExpr::TOP),
                found: pending.source.clone(),
                reason: reason(pending.source_span, ReasonKind::CallArg { index: 1 }),
            });
        }
    }
    if !constraints.is_empty() {
        // 既定値を選ぶ前に Top の要求を解く。既に注釈で決まった狭い型は
        // 書き換えず、後の必須受理で unknownSource として拒否する。
        return constraints;
    }
    let mut waiting = Vec::new();
    let checks_pending = ctx
        .scoped_calls
        .pending
        .iter()
        .any(|pending| pending.check && can_default(&pending.source));
    // 合流などで同じ未確定の型変数を共有する検査は、一括で既定値を選ぶ。
    // 狭い既定値が食い違えば Top とし、走査順で先の範囲へ固定しない。
    let mut defaults = BTreeMap::new();
    if final_pass {
        for pending in &ctx.scoped_calls.pending {
            if pending.check
                && can_default(&pending.source)
                && let ITy::Var(variable) = solver.zonk(&pending.source)
            {
                defaults
                    .entry(variable.0)
                    .and_modify(|range| {
                        if *range != pending.fallback {
                            *range = RangeIndex::TOP;
                        }
                    })
                    .or_insert_with(|| pending.fallback.clone());
            }
        }
    }
    for pending in std::mem::take(&mut ctx.scoped_calls.pending) {
        let source = candidate_index(solver, &pending.source, pending.kind);
        let destination = pending
            .destination
            .as_ref()
            .and_then(|ty| candidate_index(solver, ty, pending.kind));
        let unresolved = source.is_none() || pending.destination.is_some() && destination.is_none();
        if unresolved
            && (!final_pass || !can_default(&pending.source) || checks_pending && !pending.check)
        {
            waiting.push(pending);
            continue;
        }
        let source = source.unwrap_or_else(|| {
            if let ITy::Var(variable) = solver.zonk(&pending.source)
                && let Some(range) = defaults.get(&variable.0)
            {
                return range.clone();
            }
            pending.fallback
        });
        // 旧入口は起点を受け取らず、確定した上限も絶対形だけを許す。
        // 必須の被覆判定へ進む前に形を断り、Top で代用しない
        // （Lean ScopeLegacyContracts.checkPathIn）。
        if pending.check
            && pending.kind == BuiltinTypeId::PATH_IN
            && source
                .range()
                .is_some_and(|range| !matches!(range, RangeExpr::Absolute(_)))
        {
            ctx.diagnostic(legacy_path_scope_error(pending.span));
            continue;
        }
        let annotations = std::iter::once(&pending.source)
            .chain(pending.destination.iter())
            .filter_map(|ty| solver.scope_annotation(ty))
            .collect::<Vec<_>>();
        if !annotations.is_empty() {
            ctx.scoped_calls
                .annotations
                .insert(pending.call, annotations);
        }
        let mut ranges = vec![source.clone()];
        if let Some(target) = &pending.destination {
            if let Some(destination) = destination {
                if let Some(analysis) = &mut ctx.scoped_calls.analysis {
                    analysis.select_index(pending.call, destination.clone());
                }
                ranges.push(destination.clone());
                constraints.push(Constraint::Equal {
                    expected: opaque_index(pending.kind, destination),
                    found: target.clone(),
                    reason: reason(pending.span, ReasonKind::ScopeResult),
                });
            } else {
                // 対応する検査済みの戻り型がなければ、拡大の行き先を補わない。
                ctx.diagnostic(
                    DiagBuilder::new(DiagCode::E0407)
                        .primary(pending.span)
                        .help(if pending.kind == BuiltinTypeId::PATH_IN {
                            "scope_widen_path"
                        } else {
                            "scope_widen_request"
                        })
                        .build(),
                );
                constraints.push(Constraint::Equal {
                    expected: ITy::Error,
                    found: target.clone(),
                    reason: reason(pending.span, ReasonKind::ScopeResult),
                });
            }
        }
        constraints.push(Constraint::Equal {
            expected: opaque_index(pending.kind, source),
            found: pending.source,
            reason: if pending.check {
                reason(pending.span, ReasonKind::ScopeResult)
            } else {
                reason(pending.source_span, ReasonKind::CallArg { index: 1 })
            },
        });
        ctx.decls
            .out
            .call_ranges
            .insert(pending.head, ranges.clone());
        ctx.remember_range_names(&ranges);
        ctx.scoped_calls.ranges.insert(pending.call, ranges);
    }
    ctx.scoped_calls.pending = waiting;
    // 検査の成功型を先に一括で確定してから、入力の型と同じ範囲を潜在効果へ写す。
    // 個別の候補ごとに solver 全体を再訪しない。
    let mut waiting_io = Vec::new();
    for pending in std::mem::take(&mut ctx.scoped_calls.pending_io) {
        if let Some(index) = candidate_index(solver, &pending.source, pending.kind)
            && (index.variable().is_some() || index.clause_variable().is_some())
        {
            ctx.decls
                .out
                .call_ranges
                .insert(pending.head, vec![index.clone()]);
            let site = reason(
                pending.span,
                ReasonKind::CallArg {
                    index: pending.position.saturating_add(1),
                },
            );
            constraints.push(Constraint::Equal {
                expected: opaque_index(pending.kind, index.clone()),
                found: pending.source,
                reason: site.clone(),
            });
            let Some(signature) = ctx.decls.out.range_signatures.get(pending.binding).cloned()
            else {
                ctx.diagnostic(internal_diagnostic(
                    "check",
                    "open single-target operation has no range signature",
                    None,
                    FaultThread::Stage,
                ));
                continue;
            };
            let Some(scheme) = ctx.decls.out.decl_types.get(pending.binding).cloned() else {
                ctx.diagnostic(internal_diagnostic(
                    "check",
                    "open single-target operation has no scheme",
                    None,
                    FaultThread::Stage,
                ));
                continue;
            };
            let concrete = instantiate_open(&scheme, std::slice::from_ref(&index));
            let mut effects = concrete.effects;
            if matches!(
                signature.shape,
                crate::types::signature::IoShape::Single { .. }
            ) && let Some(crate::types::EffectName::Builtin(_, effect_index)) =
                effects.names.first_mut()
            {
                *effect_index = index;
            }
            let effect = IEffect {
                failures: effects.failures.iter().map(super::context::lift).collect(),
                fixed: crate::types::EffectSet {
                    failures: Vec::new(),
                    names: effects.names,
                    vars: Vec::new(),
                },
                var: None,
            };
            for (sub, sup) in [
                (effect.clone(), pending.latent.clone()),
                (pending.latent, effect),
            ] {
                // solve_pair は繰り返しの中でしか型以外の制約を次の分類へ戻さない。
                // 行の制約は登録の入口へ直接渡す。
                ctx.add(Constraint::EffSub {
                    relation: crate::typeck::infer::EffectRelation::Structural,
                    sub,
                    sup,
                    reason: site.clone(),
                });
            }
            continue;
        }
        let source = match candidate(solver, &pending.source, pending.kind) {
            Ok(source) => source,
            Err(()) => {
                ctx.diagnostic(fixed_range_error());
                continue;
            }
        };
        if source.is_none()
            && (!final_pass
                || checks_pending
                || selected.is_some_and(|(nodes, _)| !nodes.contains(&pending.head)))
        {
            waiting_io.push(pending);
            continue;
        }
        let source = source.unwrap_or(RangeExpr::TOP);
        let ranges = vec![source.clone()];
        let operation = ctx
            .decls
            .resolved
            .bindings
            .get(pending.binding)
            .is_some_and(|binding| matches!(binding.kind, crate::resolve::BindingKind::Op { .. }));
        let concrete = ctx
            .decls
            .out
            .range_signatures
            .get(pending.binding)
            .zip(ctx.decls.out.decl_types.get(pending.binding))
            .and_then(|(signature, scheme)| signature.instantiate(scheme, &ranges, operation));
        let Some((concrete, (types, rows))) = concrete.zip(ctx.type_args.get(pending.head)) else {
            ctx.diagnostic(internal_diagnostic(
                "check",
                "single-target operation scope instantiation was incomplete",
                None,
                FaultThread::Stage,
            ));
            continue;
        };
        let effect = substitute_effect(&concrete.effects, types, rows);
        let site = reason(
            pending.span,
            ReasonKind::CallArg {
                index: pending.position.saturating_add(1),
            },
        );
        constraints.push(Constraint::Equal {
            expected: opaque(pending.kind, source),
            found: pending.source,
            reason: site.clone(),
        });
        for (sub, sup) in [
            (effect.clone(), pending.latent.clone()),
            (pending.latent, effect),
        ] {
            // solve_pair は型の制約だけを処理するため、行の制約は solver の
            // 既存の登録入口へ次の再訪で渡す（設計書 02-05「Constraint solving」）。
            ctx.add(Constraint::EffSub {
                relation: EffectRelation::Structural,
                sub,
                sup,
                reason: site.clone(),
            });
        }
        ctx.decls.out.call_ranges.insert(
            pending.head,
            ranges.iter().cloned().map(RangeIndex::fixed_expr).collect(),
        );
    }
    ctx.scoped_calls.pending_io = waiting_io;
    constraints
}

fn diagnostic(
    declaration: ScopeDeclaration,
    span: Span,
    failure: ScopeCoverFailure,
    budget: Option<ScopeInputStop>,
    runs: &[(ScopeRunKind, ScopeInputStop)],
) -> crate::diag::Diagnostic {
    use crate::diag::data::{
        BudgetAnalysis, BudgetResource, BudgetScope, DiagData, ScopeBudget, ScopeData, ScopeReason,
        ScopeRole,
    };
    let reason = match failure {
        ScopeCoverFailure::NotCovered => ScopeReason::NotCovered,
        ScopeCoverFailure::UnknownSource => ScopeReason::UnknownSource,
        ScopeCoverFailure::BudgetExceeded => ScopeReason::BudgetExceeded,
    };
    let mut builder = DiagBuilder::new(DiagCode::E0519)
        .arg("effect", declaration.name())
        .primary_label(span, "scope_label")
        .note("scope_rule")
        .help(match failure {
            ScopeCoverFailure::NotCovered => "scope_coverage",
            ScopeCoverFailure::UnknownSource => match declaration {
                ScopeDeclaration::CheckPath
                | ScopeDeclaration::CheckPathAt
                | ScopeDeclaration::CheckRequest => "scope_check_unknown",
                ScopeDeclaration::PathValue
                | ScopeDeclaration::RequestValue
                | ScopeDeclaration::WidenPath
                | ScopeDeclaration::WidenRequest => "scope_unknown",
            },
            ScopeCoverFailure::BudgetExceeded => match budget {
                Some(ScopeInputStop::NumberingLimit { .. }) => "scope_numbering_help",
                _ => "scope_budget_help",
            },
        });
    // 機械の読み手には、注記の文と同じ超過を型の付いた値で渡す（設計書 02-10「JSON format」）。
    let mut budgets = Vec::new();
    // 超えた解析ごとに、本体か全体か、操作数か保持数かと、その上限を示す
    // （設計書 02-10「Internal representation of diagnostics」）。
    if failure == ScopeCoverFailure::BudgetExceeded {
        let caps = limits();
        for (kind, stop) in runs {
            let ScopeInputStop::BudgetExceeded { scope, resource } = *stop else {
                continue;
            };
            let cap = match scope {
                ScopeBudgetScope::Body => caps.body,
                ScopeBudgetScope::Whole => caps.whole,
            };
            let limit = match resource {
                ScopeBudgetResource::Operations => cap.operations,
                ScopeBudgetResource::Items => cap.items,
            };
            budgets.push(ScopeBudget {
                analysis: match kind {
                    ScopeRunKind::Legacy => BudgetAnalysis::Legacy,
                    ScopeRunKind::At => BudgetAnalysis::At,
                },
                resource: match resource {
                    ScopeBudgetResource::Operations => BudgetResource::Operations,
                    ScopeBudgetResource::Items => BudgetResource::Items,
                },
                scope: match scope {
                    ScopeBudgetScope::Body => BudgetScope::Body,
                    ScopeBudgetScope::Whole => BudgetScope::Whole,
                },
                limit,
            });
            let scope = match scope {
                ScopeBudgetScope::Body => super::text::SCOPE_BUDGET_BODY,
                ScopeBudgetScope::Whole => super::text::SCOPE_BUDGET_WHOLE,
            };
            let resource = match resource {
                ScopeBudgetResource::Operations => super::text::SCOPE_BUDGET_OPERATIONS,
                ScopeBudgetResource::Items => super::text::SCOPE_BUDGET_ITEMS,
            };
            let limit = super::text::scope_budget_limit(limit);
            builder = match kind {
                ScopeRunKind::Legacy => builder
                    .arg("legacyBudgetScope", scope)
                    .arg("legacyBudgetResource", resource)
                    .arg("legacyBudgetLimit", limit)
                    .note("scope_budget_legacy"),
                ScopeRunKind::At => builder
                    .arg("atBudgetScope", scope)
                    .arg("atBudgetResource", resource)
                    .arg("atBudgetLimit", limit)
                    .note("scope_budget_at"),
            };
        }
    }
    if failure == ScopeCoverFailure::BudgetExceeded
        && let Some(ScopeInputStop::NumberingLimit { max_operations }) = budget
    {
        budgets.push(ScopeBudget {
            analysis: BudgetAnalysis::Numbering,
            resource: BudgetResource::Events,
            scope: BudgetScope::Whole,
            limit: max_operations,
        });
        builder = builder
            .arg(
                "numberingLimit",
                super::text::scope_numbering_limit(max_operations),
            )
            .note("scope_numbering");
    }
    // 理由は人向けには文で示し、理由の名前は主文と `data` に残す。
    builder = builder.note(match failure {
        ScopeCoverFailure::NotCovered => "reason_not_covered",
        ScopeCoverFailure::UnknownSource => "reason_unknown_source",
        ScopeCoverFailure::BudgetExceeded => match budget {
            Some(ScopeInputStop::NumberingLimit { .. }) => "reason_numbering",
            _ => "reason_budget",
        },
    });
    // 由来の未知は、範囲が決まらず Top で判定したことを主文で述べる
    // （設計書 02-10「Internal representation of diagnostics」）。
    let unknown = failure == ScopeCoverFailure::UnknownSource;
    let (role, message) = match declaration {
        ScopeDeclaration::CheckPath
        | ScopeDeclaration::CheckPathAt
        | ScopeDeclaration::CheckRequest => (
            ScopeRole::Check,
            if unknown {
                "scope_check_undetermined"
            } else {
                "scope_check"
            },
        ),
        ScopeDeclaration::PathValue | ScopeDeclaration::RequestValue => (
            ScopeRole::Projection,
            if unknown {
                "scope_projection_undetermined"
            } else {
                "scope_projection"
            },
        ),
        ScopeDeclaration::WidenPath | ScopeDeclaration::WidenRequest => (
            ScopeRole::Widen,
            if unknown {
                "scope_widen_undetermined"
            } else {
                "scope_widen"
            },
        ),
    };
    let mut diagnostic = builder.build_variant(message);
    diagnostic.data = Some(DiagData::Scope(Box::new(ScopeData {
        role,
        reason,
        definition: None,
        surface_preorder: None,
        required: None,
        known: None,
        uncovered_atom: None,
        source: None,
        budget: budgets,
    })));
    diagnostic
}

/// 診断の `data` の Scope の値。`diagnostic` が必ず置く。
fn scope_data(diag: &mut crate::diag::Diagnostic) -> Option<&mut crate::diag::data::ScopeData> {
    match diag.data.as_mut() {
        Some(crate::diag::data::DiagData::Scope(data)) => Some(data.as_mut()),
        Some(crate::diag::data::DiagData::MissingArms(_)) | None => None,
    }
}

/// 拒否した呼び出しを囲む定義を示す。人向けには利用者の定義名だけを示し、先行順の番号は
/// `data` だけに置く（設計書 02-10「Internal representation of diagnostics」「JSON format」）。
fn locate_rejection(diag: &mut crate::diag::Diagnostic, rejection: &ScopeRejection) {
    let (definition, display) = super::text::scope_definition(&rejection.definition);
    diag.notes.push(super::text::scope_note(
        "call_definition",
        &[("definition", display)],
    ));
    if let Some(data) = scope_data(diag) {
        data.definition = Some(definition);
        data.surface_preorder = rejection.preorder;
    }
}

/// 診断だけの補足を作る。受理の判定・範囲の列・事実は書き換えない。
fn explain_rejection(
    diag: &mut crate::diag::Diagnostic,
    annotations: &BTreeMap<NodeId, Vec<Span>>,
    analysis: &ScopeAnalysis,
    call: &ScopeCall,
    ranges: &[RangeIndex],
    names: &[(RangeIndex, crate::types::RangeVariableName)],
) {
    use crate::diag::data::ScopeSource;
    // 範囲変数は宣言の名前で示し、内部の番号を出さない（設計書 02-10「Displaying types」）。
    let show = |index: &RangeIndex| {
        super::text::diagnostic_scope_range(index, || {
            match names.iter().find(|(known, _)| known == index) {
                Some((_, name)) => name.clone(),
                None => index.range_variable_name(&[], &[]),
            }
        })
    };
    let required: Vec<_> = ranges.iter().map(show).collect();
    match required.as_slice() {
        [] => {}
        [source, destination]
            if matches!(
                call.declaration,
                ScopeDeclaration::WidenPath | ScopeDeclaration::WidenRequest
            ) =>
        {
            // 拡大の二つの範囲は元と行き先を区別し、並びの順を読者に推測させない。
            diag.notes.push(super::text::scope_note(
                "required_widen",
                &[
                    (
                        "source",
                        super::text::scope_ranges_text(std::slice::from_ref(source)),
                    ),
                    (
                        "destination",
                        super::text::scope_ranges_text(std::slice::from_ref(destination)),
                    ),
                ],
            ));
        }
        _ => diag.notes.push(super::text::scope_note(
            "required",
            &[("required", super::text::scope_ranges_text(&required))],
        )),
    }
    let mut known_ranges = None;
    let mut all_known = false;
    if let Ok(requirements) = analysis.required_ranges(call) {
        all_known = !requirements.is_empty()
            && requirements
                .iter()
                .flatten()
                .all(|requirement| matches!(requirement, ScopeRequired::Known(_)));
        let mut known = Vec::new();
        for requirement in requirements.into_iter().flatten() {
            let Ok(index) = requirement.index() else {
                continue;
            };
            let shown = show(&index);
            if !known.contains(&shown) {
                known.push(shown);
            }
        }
        if !known.is_empty() {
            diag.notes.push(super::text::scope_note(
                "known",
                &[("known", super::text::scope_ranges_text(&known))],
            ));
        }
        known_ranges = Some(known);
    }
    for span in annotations.get(&call.node).into_iter().flatten() {
        if !diag.secondary.iter().any(|label| label.span == *span) {
            diag.secondary.push(crate::diag::Label {
                span: *span,
                text: super::text::SCOPE_CONTRACT_ANNOTATION.into(),
            });
        }
    }
    let mut sources = Vec::new();
    for facts in analysis
        .calls
        .iter()
        .filter(|facts| facts.key.surface_preorder == call.preorder)
    {
        for argument in &facts.arguments {
            if let ScopeArgument::Local {
                id,
                fact: Some(ScopeFact::Checked { origin, success_id }),
            } = argument
                && id == success_id
                && !sources.contains(&origin.key.surface_preorder)
            {
                sources.push(origin.key.surface_preorder);
            }
        }
    }
    let source = if matches!(
        call.declaration,
        ScopeDeclaration::CheckPath | ScopeDeclaration::CheckRequest
    ) && all_known
    {
        diag.notes.push(super::text::SCOPE_LITERAL_SOURCE.into());
        ScopeSource::LiteralConditions
    } else if sources.is_empty() {
        let (text, source) = if analysis.input.stopped.is_some() {
            (
                super::text::SCOPE_NUMBERING_SOURCE,
                ScopeSource::NumberingStopped,
            )
        } else if analysis.stopped.is_some() {
            (
                super::text::SCOPE_BUDGET_SOURCE,
                ScopeSource::AnalysisBudget,
            )
        } else if matches!(
            call.declaration,
            ScopeDeclaration::CheckPath | ScopeDeclaration::CheckRequest
        ) {
            (
                super::text::SCOPE_UNKNOWN_CONDITIONS,
                ScopeSource::UnknownConditions,
            )
        } else {
            (super::text::SCOPE_UNKNOWN_SOURCE, ScopeSource::NoProvenance)
        };
        diag.notes.push(text.into());
        source
    } else {
        for preorder in sources {
            diag.notes.push(super::text::scope_note(
                "success_source",
                &[(
                    "definition",
                    super::text::scope_definition(&analysis.input.body_key.definition).1,
                )],
            ));
            if let Some(occurrence) = analysis
                .input
                .occurrences
                .iter()
                .find(|occurrence| occurrence.preorder == preorder)
            {
                diag.secondary.push(crate::diag::Label {
                    span: occurrence.span,
                    text: super::text::SCOPE_SUCCESS_CHECK.into(),
                });
            }
        }
        ScopeSource::SuccessfulCheck
    };
    if let Some(data) = scope_data(diag) {
        data.required = Some(required);
        data.known = known_ranges;
        data.source = Some(source);
    }
}

/// 型付けで保留した必須の判定の拒否を、受理と同じ E0519 として報告する。ほかの誤りがあっても
/// 報告する。E0519 にできない呼び出しは、保留した E0401 を出して利用者の誤りを残す。ほかに
/// 誤りが一つもないのに E0519 にできない場合だけ、処理系の不具合として内部の誤りも出す
/// （設計書 02-10「Internal representation of diagnostics」、02-05「Inputs for mandatory Scope checking」）。
fn report_deferred_rejections(decls: &mut super::decls::Decls<'_>) {
    let other_errors = decls
        .diagnostics
        .iter()
        .any(crate::diag::Diagnostic::is_error);
    let mut unreported = false;
    for body in &mut decls.scope_analyses {
        if body.deferred_rejections.is_empty() {
            continue;
        }
        let input = body
            .input
            .as_ref()
            .and_then(|original| original.binding)
            .and_then(|binding| decls.out.scope_inputs.lookup(binding));
        // 番号を確定できない（ほかの型の誤りで補間の変換が決まらないなど）本体では、
        // 番号のない E0519 を作らず、保留した E0401 を出す。
        let renumbered = match (input, &mut body.analysis) {
            (Some(input), Some(analysis)) => analysis
                .renumber(input.numbered(DEFAULT_NUMBERING_OPERATIONS))
                .is_ok(),
            _ => false,
        };
        for (node, narrow, mismatch) in std::mem::take(&mut body.deferred_rejections) {
            let rejection = body
                .analysis
                .as_ref()
                .filter(|_| renumbered)
                .and_then(|analysis| {
                    let call = analysis.input.calls.iter().find(|call| call.node == node)?;
                    let span = body.spans.get(&node).copied()?;
                    match analysis.accept_call(call, std::slice::from_ref(&narrow)) {
                        Err(ScopeAcceptError::Rejected(rejection)) => {
                            Some((analysis, call, span, rejection))
                        }
                        Ok(()) | Err(ScopeAcceptError::InputStopped(_)) => None,
                    }
                });
            let Some((analysis, call, span, rejection)) = rejection else {
                decls.diagnostics.push(mismatch);
                unreported = true;
                continue;
            };
            // 拡大の行き先は確定した列のものを使い、元の位置だけを食い違った型の添字にする。
            let mut ranges = body.ranges.get(&node).cloned().unwrap_or_default();
            match ranges.first_mut() {
                Some(first) => *first = narrow.clone(),
                None => ranges.push(narrow.clone()),
            }
            let mut diag = diagnostic(
                call.declaration,
                span,
                rejection.reason,
                analysis.stopped,
                &analysis.budget_stops(),
            );
            explain_rejection(
                &mut diag,
                &body.annotations,
                analysis,
                call,
                &ranges,
                &body.range_names,
            );
            locate_rejection(&mut diag, &rejection);
            decls.diagnostics.push(diag);
        }
    }
    if unreported && !other_errors {
        decls.diagnostics.push(deferred_rejection_fault());
    }
}

#[cold]
#[inline(never)]
fn deferred_rejection_fault() -> crate::diag::Diagnostic {
    internal_diagnostic(
        "check",
        "a deferred scope rejection could not be reported as E0519",
        None,
        FaultThread::Stage,
    )
}

/// 表層の番号だけを確定し直し、解析を再実行せず全定義とメソッドを受理する。
pub(super) fn accept_program(decls: &mut super::decls::Decls<'_>) {
    report_deferred_rejections(decls);
    if decls
        .diagnostics
        .iter()
        .any(crate::diag::Diagnostic::is_error)
    {
        return;
    }
    let mut bodies = std::mem::take(&mut decls.scope_analyses);
    // 表層の受理入口は通常の定義を全て調べてから実装メソッドへ進む
    // （設計書 01-12「Acceptance and rejection reasons of mandatory Scope checking」）。
    bodies.sort_by_key(|body| {
        body.input
            .as_ref()
            .and_then(|input| input.binding)
            .and_then(|binding| decls.resolved.bindings.get(binding))
            .is_some_and(|binding| {
                matches!(binding.kind, crate::resolve::BindingKind::ImplFn { .. })
            })
    });
    for mut body in bodies {
        let Some(original) = &body.input else {
            continue;
        };
        let Some(input) = original
            .binding
            .and_then(|binding| decls.out.scope_inputs.lookup(binding))
        else {
            continue;
        };
        let Some(analysis) = &mut body.analysis else {
            continue;
        };
        if analysis
            .renumber(input.numbered(DEFAULT_NUMBERING_OPERATIONS))
            .is_err()
        {
            decls.diagnostics.push(internal_diagnostic(
                "check",
                "scope numbering could not be finalized",
                None,
                FaultThread::Stage,
            ));
            break;
        }
        if analysis.stopped.is_some_and(|stop| {
            !matches!(
                stop,
                ScopeInputStop::BudgetExceeded { .. } | ScopeInputStop::NumberingLimit { .. }
            )
        }) {
            decls.diagnostics.push(internal_diagnostic(
                "check",
                "scope acceptance input stopped without a budget result",
                None,
                FaultThread::Stage,
            ));
            return;
        }
        let calls = if analysis.input.stopped.is_some() {
            input.rule_calls()
        } else {
            analysis.input.calls.clone()
        };
        for call in calls {
            // At は旧 API の由来の必須判定を使わず、resolve_at で種類・番号と
            // 期待型への適合を確かめる（Lean AtCallAdmissibleR）。
            if call.declaration == ScopeDeclaration::CheckPathAt {
                if !body.accepted_at.contains(&call.node) {
                    decls.diagnostics.push(at_signature_error());
                    return;
                }
                continue;
            }
            let ranges = body.ranges.get(&call.node).map_or(&[][..], Vec::as_slice);
            // 必須判定の未知・超過を先に分類する。型付けの widen 許容はその後に確かめる。
            let accepted = analysis.accept_call(&call, ranges).and_then(|()| {
                match decls.out.range_signatures.get(call.binding) {
                    Some(signature)
                        if !signature.admits_indices(
                            ranges,
                            input
                                .binding
                                .and_then(|binding| decls.out.range_signatures.get(binding))
                                .map_or(&[], |signature| signature.kinds.as_slice()),
                        ) =>
                    {
                        // widen の S が R を覆わないときは、S に対する Required の
                        // 未知・超過を先に報告する。既知の事実だけが notCovered になる。
                        if matches!(
                            call.declaration,
                            ScopeDeclaration::WidenPath | ScopeDeclaration::WidenRequest
                        ) {
                            analysis.accept_call(&call, ranges.get(1..).unwrap_or_default())?;
                        }
                        Err(ScopeAcceptError::Rejected(ScopeRejection {
                            definition: analysis.input.body_key.definition.clone(),
                            preorder: analysis.input.stopped.is_none().then_some(call.preorder),
                            node: call.node,
                            reason: ScopeCoverFailure::NotCovered,
                        }))
                    }
                    _ => Ok(()),
                }
            });
            if let Err(error) = accepted {
                match error {
                    ScopeAcceptError::Rejected(rejection) => {
                        if let Some(span) = body.spans.get(&call.node).copied() {
                            let mut diag = diagnostic(
                                call.declaration,
                                span,
                                rejection.reason,
                                analysis.stopped,
                                &analysis.budget_stops(),
                            );
                            explain_rejection(
                                &mut diag,
                                &body.annotations,
                                analysis,
                                &call,
                                ranges,
                                &body.range_names,
                            );
                            // 番号付けの停止では番号を補わず、Run だけの超過では確定した番号を使う。
                            locate_rejection(&mut diag, &rejection);
                            decls.diagnostics.push(diag);
                        } else {
                            decls.diagnostics.push(internal_diagnostic(
                                "check",
                                "rejected scope call had no source span",
                                None,
                                FaultThread::Stage,
                            ));
                        }
                    }
                    ScopeAcceptError::InputStopped(_) => {
                        decls.diagnostics.push(internal_diagnostic(
                            "check",
                            "scope acceptance input was incomplete",
                            None,
                            FaultThread::Stage,
                        ))
                    }
                }
                return;
            }
        }
    }
}

pub(super) fn open_effects_covered(
    caller: &crate::types::EffectSet,
    callee: &crate::types::EffectSet,
) -> bool {
    callee.names.iter().all(|callee_name| {
        caller
            .names
            .iter()
            .any(|caller_name| match (caller_name, callee_name) {
                (
                    crate::types::EffectName::Builtin(caller_id, caller_index),
                    crate::types::EffectName::Builtin(callee_id, callee_index),
                ) => caller_id == callee_id && index_covers_all(caller_index, callee_index),
                (
                    crate::types::EffectName::User(caller_id, caller_index),
                    crate::types::EffectName::User(callee_id, callee_index),
                ) => caller_id == callee_id && index_covers_all(caller_index, callee_index),
                _ => false,
            })
    })
}

fn index_covers_all(caller: &RangeIndex, callee: &RangeIndex) -> bool {
    // 通常の被覆。Top は閉じた範囲を覆うが、宣言した範囲の変数も節の剛な範囲の変数も
    // 覆わない。節の境界の比較は `open_effects_covered_at` が
    // `RangeIndex::covers_at_clause_boundary` で行う（設計書 01-06「Effect subsumption」）。
    caller.covers(callee)
}

/// `open_effects_covered` の節の境界の版。呼出し元の宣言の効果の原子が、呼ばれる側の
/// 開いた範囲の効果の各原子を `EffectName::covers_at_clause_boundary` で覆うかを見る。
/// 節の本体は後回しで型付けられ、ここで比べる相手は関数の宣言の効果なので、今の節の
/// 文脈（`closing`）の範囲変数を Top が覆うことを認める。受理の可否の精密な判定は
/// 解く段の境界の比較が受け持つ（設計書 01-06「Effect subsumption」。Lean の
/// `ClauseCoverage.AtomCovers`）。
pub(super) fn open_effects_covered_at(
    caller: &crate::types::EffectSet,
    callee: &crate::types::EffectSet,
    closing: &[NodeId],
) -> bool {
    callee.names.iter().all(|callee_name| {
        caller
            .names
            .iter()
            .any(|caller_name| caller_name.covers_at_clause_boundary(callee_name, closing))
    })
}

/// 開いた範囲の列の選択の結果。対象の引数の型がまだ型変数なら、
/// 解けた後にもう一度選ぶ（`Deferred`）。
enum SymbolicRanges {
    Ready(Vec<RangeIndex>),
    Deferred,
    Rejected,
}

fn symbolic_ranges(
    signature: &crate::types::signature::RangeSignature,
    ranges: &[RangeExpr],
    scheme: &Scheme,
    active_args: &[(Option<String>, ITy)],
) -> SymbolicRanges {
    if !ranges.contains(&RangeExpr::TOP) {
        if !signature.admits(ranges) {
            return SymbolicRanges::Rejected;
        }
        return SymbolicRanges::Ready(ranges.iter().cloned().map(RangeIndex::fixed_expr).collect());
    }
    let crate::types::signature::IoShape::Single { kind, position } = signature.shape else {
        return SymbolicRanges::Rejected;
    };
    let mut indices = Vec::with_capacity(ranges.len());
    for (slot, range) in ranges.iter().enumerate() {
        if range != &RangeExpr::TOP {
            indices.push(RangeIndex::fixed_expr(range.clone()));
            continue;
        }
        let Some(name) = usize::try_from(position)
            .ok()
            .and_then(|position| scheme.param_names.get(position))
        else {
            return SymbolicRanges::Rejected;
        };
        let argument = active_args
            .iter()
            .find_map(|(argument_name, ty)| (argument_name.as_deref() == Some(name)).then_some(ty))
            .or_else(|| {
                usize::try_from(position)
                    .ok()
                    .and_then(|position| active_args.get(position).map(|(_, ty)| ty))
            });
        let Some(argument) = argument else {
            return SymbolicRanges::Rejected;
        };
        let Some(index) = concrete_range_index(argument, kind) else {
            // 対象の引数の型がまだ解けていないなら、解いた後に引数の型から選ぶ
            // （結果型や宣言した効果から範囲を逆算しない）。
            return if unresolved_range_type(argument) {
                SymbolicRanges::Deferred
            } else {
                SymbolicRanges::Rejected
            };
        };
        if signature.kinds.get(slot).copied() != Some(kind) {
            return SymbolicRanges::Rejected;
        }
        indices.push(index);
    }
    match signature.admission {
        crate::types::signature::RangeAdmission::Any => SymbolicRanges::Ready(indices),
        crate::types::signature::RangeAdmission::Covers { outer, inner } => {
            let outer = usize::try_from(outer).ok().and_then(|i| indices.get(i));
            let inner = usize::try_from(inner).ok().and_then(|i| indices.get(i));
            let covered =
                matches!((outer, inner), (Some(outer), Some(inner)) if outer.covers(inner));
            if covered {
                SymbolicRanges::Ready(indices)
            } else {
                SymbolicRanges::Rejected
            }
        }
    }
}

/// 引数の式の型が、まだ解けていない型変数か（篩の芯を見る）。
fn unresolved_range_type(ty: &ITy) -> bool {
    match ty {
        ITy::Var(_) => true,
        ITy::Refined(refined) => unresolved_range_type(&refined.base),
        ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => false,
    }
}

fn concrete_range_index(ty: &ITy, kind: Kind) -> Option<RangeIndex> {
    match ty {
        ITy::Con(TyCon::Builtin(id), args, index)
            if args.is_empty() && id.value_kind() == Some(kind) =>
        {
            Some(index.clone())
        }
        ITy::Refined(refined) => concrete_range_index(&refined.base, kind),
        ITy::Var(_)
        | ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error => None,
    }
}

fn instantiate_open(scheme: &Scheme, ranges: &[RangeIndex]) -> Scheme {
    let mut out = scheme.clone();
    out.params = scheme
        .params
        .iter()
        .map(|ty| instantiate_ty(ty, ranges))
        .collect();
    out.ret = instantiate_ty(&scheme.ret, ranges);
    out.effects = instantiate_effects(&scheme.effects, ranges);
    out
}

fn instantiate_ty(ty: &crate::types::Ty, ranges: &[RangeIndex]) -> crate::types::Ty {
    use crate::types::{FnTy, Ty};
    match ty {
        Ty::Con(con, args, index) => Ty::Con(
            *con,
            args.iter().map(|arg| instantiate_ty(arg, ranges)).collect(),
            instantiate_index(index, ranges),
        ),
        Ty::Refined(refined) => Ty::refined_shared(
            instantiate_ty(refined.base(), ranges),
            refined.binder().clone(),
            crate::types::refine::SharedPred::clone(refined.pred_shared()),
        ),
        Ty::Fn(function) => Ty::Fn(Box::new(FnTy {
            param_names: function.param_names.clone(),
            params: function
                .params
                .iter()
                .map(|param| instantiate_ty(param, ranges))
                .collect(),
            ret: instantiate_ty(&function.ret, ranges),
            effects: instantiate_effects(&function.effects, ranges),
        })),
        Ty::App(head, args) => Ty::App(
            *head,
            args.iter().map(|arg| instantiate_ty(arg, ranges)).collect(),
        ),
        Ty::Param(_) | Ty::Rigid { .. } => ty.clone(),
    }
}

fn instantiate_effects(
    effects: &crate::types::EffectSet,
    ranges: &[RangeIndex],
) -> crate::types::EffectSet {
    use crate::types::{EffectName, EffectSet};
    EffectSet {
        failures: effects
            .failures
            .iter()
            .map(|failure| instantiate_ty(failure, ranges))
            .collect(),
        names: effects
            .names
            .iter()
            .map(|name| match name {
                EffectName::Builtin(id, index) => {
                    EffectName::Builtin(*id, instantiate_index(index, ranges))
                }
                EffectName::User(id, index) => {
                    EffectName::User(*id, instantiate_index(index, ranges))
                }
            })
            .collect(),
        vars: effects.vars.clone(),
    }
}

fn instantiate_index(index: &RangeIndex, ranges: &[RangeIndex]) -> RangeIndex {
    index
        .variable()
        .and_then(|variable| usize::try_from(variable).ok())
        .and_then(|variable| ranges.get(variable).cloned())
        .unwrap_or_else(|| index.clone())
}

/// 本体の持ち主が宣言した範囲パラメータの種類。値の位置で選んだ範囲が
/// 呼出し元の範囲変数として許されるかを `admits_indices` に渡す。
fn caller_range_kinds(body: &Body<'_, '_>) -> Vec<Kind> {
    body.owner
        .and_then(|node| body.decls.resolved.decls.get(node).copied())
        .and_then(|binding| body.decls.out.range_signatures.get(binding))
        .map(|signature| signature.kinds.clone())
        .unwrap_or_default()
}

/// 利用者の関数を値として使う位置で、期待型から宣言の範囲変数の候補を集める。
/// 全ての範囲が一つの閉じた範囲か呼出し元の範囲変数に決まったときだけ返す。
/// Top は決まらない範囲として返さない（設計書 01-06「Scoped opaque standard types」）。
/// 関数の値の範囲を期待型から決めた結果。
#[derive(PartialEq, Eq)]
enum ValueRanges {
    /// 全ての範囲パラメータが一つの閉じた範囲か呼出し元の範囲変数に決まった。
    Ready(Vec<RangeIndex>),
    /// 期待型が範囲を決めない（期待型が無い、対応する位置が無い、Top を含む）。
    Undetermined,
    /// 期待型から候補が衝突したか、決めた範囲の種類が宣言と合わない。
    Rejected,
}

fn function_value_ranges(
    scheme: &Scheme,
    signature: &crate::types::signature::RangeSignature,
    expected: &ITy,
    caller: &[Kind],
) -> ValueRanges {
    let open = ITy::Fn(Box::new(IFnTy {
        contract: IContract::Known(scheme.param_names.clone()),
        params: scheme.params.iter().map(super::context::lift).collect(),
        ret: super::context::lift(&scheme.ret),
        effect: super::context::fixed(scheme.effects.clone()),
    }));
    let mut slots: Vec<Option<RangeIndex>> = vec![None; signature.range_count()];
    // 宣言の関数型の範囲変数を、期待型の対応する位置の範囲へ写す。
    // 呼び出しの引数の範囲を集めるのと同じ走査を使う（設計書 02-05「Inputs for mandatory Scope checking」）。
    if super::calls::collect_range_indices(&open, expected, &mut slots).is_err() {
        return ValueRanges::Rejected;
    }
    let mut indices = Vec::with_capacity(slots.len());
    for slot in slots {
        match slot {
            Some(index) if index != RangeIndex::TOP => indices.push(index),
            Some(_) | None => return ValueRanges::Undetermined,
        }
    }
    if signature.admits_indices(&indices, caller) {
        ValueRanges::Ready(indices)
    } else {
        ValueRanges::Rejected
    }
}

/// 結果の期待から、引数で決まらなかった範囲だけを補う。篩の述語と潜在効果は
/// 読まず、選んだ列の種類・被覆は呼び出しの通常の具体化で検査する
/// （設計書 02-05「Constraint solving」「Determining refinement layers」）。
#[inline(never)]
pub(super) fn expected_result_ranges(
    declared: &crate::types::Ty,
    expected: &ITy,
    ranges: &mut [Option<RangeIndex>],
) -> Result<(), super::calls::RangeFailure> {
    use super::calls::RangeFailure;
    use crate::types::Ty;
    let missing: Vec<bool> = ranges.iter().map(Option::is_none).collect();
    let mut pending = vec![(declared, expected)];
    while let Some((declared, expected)) = pending.pop() {
        match (declared, expected) {
            (Ty::Refined(refined), expected) => pending.push((refined.base(), expected)),
            (declared, ITy::Refined(refined)) => pending.push((declared, &refined.base)),
            (Ty::Con(con, args, index), ITy::Con(other, targets, target_index))
                if con == other && args.len() == targets.len() =>
            {
                if let Some(variable) = index.variable() {
                    let slot = usize::try_from(variable).map_err(|_| RangeFailure::KindMismatch)?;
                    if missing
                        .get(slot)
                        .copied()
                        .ok_or(RangeFailure::KindMismatch)?
                    {
                        let candidate = ranges.get_mut(slot).ok_or(RangeFailure::KindMismatch)?;
                        match candidate {
                            Some(previous) if previous != target_index => {
                                return Err(RangeFailure::CandidateConflict);
                            }
                            Some(_) => {}
                            None => *candidate = Some(target_index.clone()),
                        }
                    }
                }
                pending.extend(args.iter().zip(targets));
            }
            (Ty::App(_, args), ITy::App(_, targets)) if args.len() == targets.len() => {
                pending.extend(args.iter().zip(targets));
            }
            (Ty::Fn(function), ITy::Fn(target)) => {
                pending.extend(function.params.iter().zip(&target.params));
                pending.push((&function.ret, &target.ret));
            }
            _ => {}
        }
    }
    Ok(())
}
