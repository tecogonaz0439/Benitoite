//! 宣言の検査と型の要約（設計書 02-05「Checking unit and procedure」「Declaration checks」）。

use super::body_map::{BodyBindingMap, BodyNodeMap};
use super::limits::{MAX_TYPE_DEPTH, TypeBudget, TypeLimit};
use super::{AliasDeclTypes, MainInfo, ProofSteps, RecordFieldTypes, TypeckOutput};
use crate::base::{BindingId, BindingMap, ModuleId, NodeId, SourceTable, Span};
use crate::diag::internal::{FaultThread, internal_diagnostic};
use crate::diag::{DiagBuilder, DiagCode, Diagnostic, Edit};
use crate::modules::{ModuleKind, ModuleTable};
use crate::resolve::{BindingKind, LocalKind, ResolveOutput};
use crate::syntax::ast::*;
use crate::types::builtin::{
    BUILTIN_EFFECTS, BuiltinEffectId, BuiltinTypeClass, BuiltinTypeId as B, find_builtin_effect,
    find_builtin_type,
};
use crate::types::refine::{self, FieldRef, Sort, SortCtx, Term, TermVar};
use crate::types::signature::{IoShape, RangeAdmission, RangeSignature};
use crate::types::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};

// parser の MAX_DEPTH=1000 に対し、容器・短絡などの追加段も数えるため4096とする。
// 交換では同じ fuel を明示入力にし、深さ停止を比較対象から区別する（設計書 02-05「Expression identity in interval analysis」）。
const INTERVAL_ANALYSIS_FUEL: u32 = 4096;

// Lean の checked*Type が使用位置に篩を持つ三つの標準型だけを正規化する。
// 利用者の record は名目型のままとする（設計書 01-12「Elaborated surface syntax and surface typing」）。
pub(super) const STANDARD_CHECKED_RECORD_NAMES: [&str; 3] = [
    "Benitoite.Range.CheckedInteger",
    "Benitoite.Range.CheckedLength",
    "Benitoite.Range.CheckedIndex",
];

/// 定義の型パラメータの番号。囲む定義の分を先に置く（`types` のモジュールの説明）。
#[derive(Clone, Default)]
pub(super) struct Scope {
    pub params: BodyBindingMap<(u32, ParamKind)>,
    pub effects: BodyBindingMap<u32>,
    /// 範囲パラメータの種類を宣言の順に並べる。位置がそのまま範囲変数の番号である。
    pub ranges: Vec<crate::types::scope::Kind>,
    /// 範囲パラメータの名前と宣言の位置。`ranges` と同じ順に並べ、診断の表示と
    /// 宣言の位置の補助ラベルに使う（設計書 02-10「Displaying types」）。
    pub range_decls: Vec<(String, Span)>,
}

/// 本体の注釈の中で、その場では正しさを決められなかったパターン。
pub(super) struct PendingPattern {
    /// パターンの項（局所か、局所の欄）。
    pub(super) term: Term,
    /// `pattern:` に書いた式の範囲。
    pub(super) span: Span,
    /// 述語の左の条件のうち、`TermVar::Bound` を含まないもの。
    pub(super) assumed: Vec<refine::Pred>,
    /// `String.isPattern` を先に書く案内を足すか。
    pub(super) order_hint: bool,
}

/// 型の中の値の束縛。番号 0 が最も内側で、外へ向かって番号が増える。
#[derive(Clone)]
struct ValueBinding {
    binding: BindingId,
    sort: Option<Sort>,
    width: Option<B>,
    /// 述語の中の名目型の検査に使う、束縛の型。
    ty: Ty,
    /// 束縛の型の篩を事実として読む型。`None` は `ty` を使う。
    fact_ty: Option<Ty>,
    /// 本体の局所の束縛か。局所だけを TermVar::Local に写す。
    local: bool,
}

/// 型の変換の位置で見える値の束縛。関数の引数と篩の束縛を、内側から順に持つ。
#[derive(Clone, Default)]
pub(super) struct ValueContext {
    bindings: Vec<ValueBinding>,
}

impl ValueContext {
    /// 外側から内側の順の束縛から、内側を先頭にした文脈を一度に作る。
    /// 局所を一つずつ先頭へ挿し込むと、本体の局所の数に対して二乗になる。
    /// sort は呼び出し側が決める。まだ決まっていない型を `finalize` すると `Unit` に
    /// なるため、その型から sort を引くと誤った sort になる。
    pub(super) fn from_outer(
        entries: impl IntoIterator<Item = (BindingId, Ty, Option<Sort>, bool)>,
    ) -> Self {
        let mut bindings: Vec<_> = entries
            .into_iter()
            .map(|(binding, ty, sort, local)| {
                let width = width_of_ty(&ty);
                ValueBinding {
                    binding,
                    sort,
                    width,
                    ty,
                    fact_ty: None,
                    local,
                }
            })
            .collect();
        bindings.reverse();
        Self { bindings }
    }

    pub(super) fn with_binding(&self, binding: BindingId, ty: Ty) -> Self {
        self.with_binding_facts(binding, ty, None)
    }

    pub(super) fn with_binding_facts(
        &self,
        binding: BindingId,
        ty: Ty,
        fact_ty: Option<Ty>,
    ) -> Self {
        let sort = sort_of_ty(&ty);
        let width = width_of_ty(&ty);
        let fact_ty = fact_ty.filter(|fact| fact != &ty);
        let mut bindings = Vec::with_capacity(self.bindings.len().saturating_add(1));
        bindings.push(ValueBinding {
            binding,
            sort,
            width,
            ty,
            fact_ty,
            local: false,
        });
        bindings.extend(self.bindings.iter().cloned());
        Self { bindings }
    }

    /// この文脈の局所でない束縛の型の篩を、今の述語の番号に開いて集める。
    pub(super) fn pattern_facts(&self) -> Vec<refine::Pred> {
        let mut facts = Vec::new();
        let mut nonlocal_index = 0u32;
        for value in &self.bindings {
            if value.local {
                continue;
            }
            let fact_ty = value.fact_ty.as_ref().unwrap_or(&value.ty);
            let Ty::Refined(_) = fact_ty else {
                nonlocal_index = nonlocal_index.saturating_add(1);
                continue;
            };
            let Some(shifted) = fact_ty.shift_values(nonlocal_index, 0) else {
                nonlocal_index = nonlocal_index.saturating_add(1);
                continue;
            };
            let Ty::Refined(ref shifted_refined) = shifted else {
                nonlocal_index = nonlocal_index.saturating_add(1);
                continue;
            };
            let opened = shifted_refined.pred().bind(&refine::ValueEnv {
                images: vec![Some(Term::Var(TermVar::Bound(nonlocal_index)))],
                shift_rest: 1,
            });
            facts.push(opened);
            nonlocal_index = nonlocal_index.saturating_add(1);
        }
        facts
    }

    fn term_var(&self, binding: BindingId) -> Option<TermVar> {
        let value = self
            .bindings
            .iter()
            .find(|value| value.binding == binding)?;
        if value.local {
            return Some(TermVar::Local(binding));
        }
        let index = self
            .bindings
            .iter()
            .filter(|value| !value.local)
            .position(|candidate| candidate.binding == binding)?;
        Some(TermVar::Bound(u32::try_from(index).ok()?))
    }

    fn type_of(&self, variable: &TermVar) -> Option<&Ty> {
        match variable {
            TermVar::Bound(index) => self
                .bindings
                .iter()
                .filter(|value| !value.local)
                .nth(usize::try_from(*index).ok()?),
            TermVar::Local(binding) => self.bindings.iter().find(|value| value.binding == *binding),
            TermVar::ArgSlot { .. } => None,
        }
        .map(|value| &value.ty)
    }

    fn width(&self, variable: &TermVar) -> Option<B> {
        let TermVar::Bound(index) = variable else {
            return None;
        };
        self.bindings
            .iter()
            .filter(|value| !value.local)
            .nth(usize::try_from(*index).ok()?)
            .and_then(|value| value.width)
    }
}

impl SortCtx for ValueContext {
    fn bound(&self, index: u32) -> Option<Sort> {
        self.bindings
            .iter()
            .filter(|value| !value.local)
            .nth(usize::try_from(index).ok()?)
            .and_then(|value| value.sort.clone())
    }

    fn local(&self, id: BindingId) -> Option<Sort> {
        self.bindings
            .iter()
            .find(|value| value.binding == id)
            .and_then(|value| value.sort.clone())
    }
}

/// 述語の写しに名前・sort・幅を渡す文脈。
struct TermContext<'a, 'd> {
    values: &'a ValueContext,
    resolved: &'a ResolveOutput,
    adts: &'a AdtTable,
    /// 型の述語のパターンの定数式を評価する宣言の表。値引数の写しでは使わない。
    decls: Option<&'a Decls<'d>>,
    /// リテラルでない定数の式の番号と値を、本体ごとの出力へ記録する。
    record: Option<&'a std::cell::RefCell<crate::base::NodeMap<std::sync::Arc<str>>>>,
    /// 写したパターンの項と式の範囲を、写した順に残す。
    pattern_spans: Option<&'a std::cell::RefCell<Vec<(Term, Span)>>>,
}

impl TermContext<'_, '_> {
    fn field_type(&self, reference: &FieldRef) -> Option<&Ty> {
        super::refine_projections::field_declared_type(self.adts, reference)
    }
}

impl SortCtx for TermContext<'_, '_> {
    fn bound(&self, index: u32) -> Option<Sort> {
        self.values.bound(index)
    }

    fn local(&self, id: BindingId) -> Option<Sort> {
        self.values.local(id)
    }
}

impl super::refine_lower::TermNames for TermContext<'_, '_> {
    fn pattern_string(&self, expression: &Expr) -> super::consts::PatternString {
        let result = self
            .decls
            .map(|decls| super::consts::pattern_string(decls, expression))
            .unwrap_or(super::consts::PatternString::Unknown);
        if let (Some(record), super::consts::PatternString::Known { value, .. }) =
            (self.record, &result)
            && !matches!(expression, Expr::Lit(_))
        {
            record
                .borrow_mut()
                .insert(expression.id(), std::sync::Arc::from(value.as_str()));
        }
        result
    }

    fn pattern_error(
        &self,
        expression: &Expr,
        pattern: &str,
        error: crate::string_pattern::ParseError,
        origins: &std::collections::BTreeSet<BindingId>,
    ) -> Box<Diagnostic> {
        Box::new(super::pattern_validity::invalid_pattern_diagnostic(
            self.decls,
            expression,
            expression.span(),
            pattern,
            error,
            origins,
        ))
    }

    fn pattern_unknown(&self, expression: &Expr) -> Box<Diagnostic> {
        Box::new(super::pattern_validity::unproved_pattern_diagnostic(
            self.decls,
            expression.span(),
            &std::collections::BTreeSet::new(),
            false,
            false,
        ))
    }

    fn pattern_failure_has_constant_diagnostic(&self, expression: &Expr) -> bool {
        let Some(decls) = self.decls else {
            return false;
        };
        let mut found = false;
        super::consts::visit_expr(expression, &mut |expr| {
            if found {
                return;
            }
            let Expr::Name(name) = expr else {
                return;
            };
            let Some(binding) = decls.reference(name.id) else {
                return;
            };
            if !matches!(
                decls.resolved.bindings.get(binding).map(|info| &info.kind),
                Some(BindingKind::Const)
            ) {
                return;
            }
            let Some(body) = decls.const_bodies.get(binding).copied() else {
                return;
            };
            if matches!(
                super::consts::pattern_string(decls, body),
                super::consts::PatternString::BudgetExceeded
                    | super::consts::PatternString::Invalid
            ) {
                found = true;
            }
        });
        found
    }

    fn record_pattern(&self, term: &Term, span: Span) {
        if let Some(spans) = self.pattern_spans {
            spans.borrow_mut().push((term.clone(), span));
        }
    }

    fn variable(&self, binding: BindingId) -> Option<TermVar> {
        self.values.term_var(binding)
    }

    fn field(&self, binding: BindingId, receiver: Option<&Term>) -> Option<FieldRef> {
        let info = self.resolved.bindings.get(binding)?;
        let BindingKind::Field { record, index } = info.kind else {
            return None;
        };
        super::refine_projections::constructor_field(
            self.adts,
            self.resolved,
            record,
            index,
            receiver.and_then(|receiver| self.nominal(receiver)),
        )
    }

    fn data_field(
        &self,
        constructor: BindingId,
        position: u32,
        receiver: &Term,
    ) -> Option<FieldRef> {
        super::refine_projections::constructor_field(
            self.adts,
            self.resolved,
            constructor,
            position,
            self.nominal(receiver),
        )
    }

    fn nominal(&self, term: &Term) -> Option<(BindingId, Vec<Ty>)> {
        let ty = if let Term::Var(variable) = term {
            self.values.type_of(variable)?.clone()
        } else if let Term::Field(reference, receiver) = term {
            super::refine_projections::substitute_receiver(
                self.field_type(reference)?,
                reference.owner,
                self.nominal(receiver),
            )
        } else {
            return None;
        };
        let Ty::Con(TyCon::Adt(data), args, _) = field_base(&ty) else {
            return None;
        };
        Some((*data, args.clone()))
    }

    fn constructor_data(&self, constructor: BindingId) -> Option<BindingId> {
        if let BindingKind::Ctor { data, .. } = self.resolved.bindings.get(constructor)?.kind {
            Some(data)
        } else {
            None
        }
    }

    fn integer_width(&self, variable: &TermVar) -> Option<B> {
        self.values.width(variable)
    }

    fn field_integer_width(&self, reference: &FieldRef, receiver: &Term) -> Option<B> {
        width_of_ty(&super::refine_projections::substitute_receiver(
            self.field_type(reference)?,
            reference.owner,
            self.nominal(receiver),
        ))
    }
}

/// 値の型の述語での sort。Lean の sort が無い型は `None` にし、`Data` で埋めない。
pub(super) fn sort_of_ty(ty: &Ty) -> Option<Sort> {
    match ty {
        Ty::Refined(refined) => sort_of_ty(refined.base()),
        Ty::Con(TyCon::Builtin(id), _, _) => sort_of_builtin(*id),
        Ty::Con(TyCon::Adt(_), _, _) => Some(Sort::Data),
        Ty::Con(TyCon::External(_), _, _)
        | Ty::Fn(_)
        | Ty::Param(_)
        | Ty::App(..)
        | Ty::Rigid { .. } => None,
    }
}

/// 組み込みの型の sort。Lean の `Ty.sort?` と同じく、sort を持たない型は `None`。
/// 分類に無い番号も sort を主張しない（篩の述語の観測を断る側に倒し、受理を広げない）。
fn sort_of_builtin(id: B) -> Option<Sort> {
    builtin_sort_class(id).flatten()
}

/// 組み込みの型の分類。外側の `None` は分類に無いことを、`Some(None)` は sort を
/// 持たないと決めたことを表す。組み込みの型は全て腕に書き、番号だけの型を `Data` で
/// 埋めない。表の全ての組み込みが分類にあることは試験で確かめる（新しい組み込みを
/// 足したとき、ここを決め忘れないため）。
fn builtin_sort_class(id: B) -> Option<Option<Sort>> {
    use crate::types::scope::Kind;
    Some(match id {
        B::INTEGER
        | B::INTEGER8
        | B::INTEGER16
        | B::INTEGER32
        | B::BYTE
        | B::UNSIGNED_INTEGER16
        | B::UNSIGNED_INTEGER32
        | B::UNSIGNED_INTEGER64 => Some(Sort::Integer),
        B::CHARACTER => Some(Sort::Character),
        B::FLOAT => Some(Sort::Float64),
        B::FLOAT32 => Some(Sort::Float32),
        B::DECIMAL => Some(Sort::Decimal),
        B::BOOLEAN => Some(Sort::Boolean),
        B::UNIT => Some(Sort::Unit),
        B::STRING => Some(Sort::String),
        B::LIST => Some(Sort::List),
        B::BYTES => Some(Sort::Bytes),
        B::MAP => Some(Sort::Map),
        B::SET => Some(Sort::Set),
        B::PATH_IN => Some(Sort::Target(Kind::Path)),
        B::REQUEST_IN => Some(Sort::Target(Kind::Endpoint)),
        B::PATH_BASES
        | B::REFERENCE
        | B::LAZY
        | B::TASK
        | B::TASK_GROUP
        | B::IO_ERROR
        | B::NETWORK_ERROR
        | B::FILE_READER
        | B::FILE_WRITER
        | B::RANDOM_GENERATOR
        | B::REGEX_PATTERN
        | B::REGEX_MATCH
        | B::HTTP_LISTENER
        | B::HTTP_EXCHANGE => None,
        _ => return None,
    })
}

pub(super) fn width_of_ty(ty: &Ty) -> Option<B> {
    match ty {
        Ty::Refined(refined) => width_of_ty(refined.base()),
        Ty::Con(TyCon::Builtin(id), _, _) => width_of_builtin(*id),
        Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => None,
    }
}

pub(super) fn kind_label(kind: crate::types::scope::Kind) -> &'static str {
    match kind {
        crate::types::scope::Kind::Path => "path",
        crate::types::scope::Kind::Host => "host",
        crate::types::scope::Kind::Endpoint => "endpoint",
    }
}

/// 値引数の型が持つ篩の sort。Lean の `Ty.sort?` と同じく、型パラメータ・
/// 関数型・外部型などは sort を持たない。値引数の型はこの sort を持たなければ
/// ならない（別名の宣言の整形式）。
fn value_parameter_sort(ty: &Ty) -> Option<Sort> {
    match ty {
        Ty::Refined(refined) => value_parameter_sort(refined.base()),
        Ty::Con(TyCon::Builtin(id), _, _) => sort_of_builtin(*id),
        Ty::Con(TyCon::Adt(_), _, _) => Some(Sort::Data),
        Ty::Con(TyCon::External(_), _, _) => None,
        Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => None,
    }
}

/// 欄の型の篩を除いた基の型。構成子の宣言はこの型を持つ。
fn field_base(ty: &Ty) -> &Ty {
    match ty {
        Ty::Refined(refined) => field_base(refined.base()),
        Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => ty,
    }
}

/// 欄の基の型（頂上の篩を除いた型）が、前の欄の値の番号を読むか。
///
/// Lean の構成子の前提 `cd.args.all (wfTy q 0 cd.ntys 0)`（`S/CheckOpen.lean` の
/// `E_ConCall`・`E_Record`・`E_RecordUpdate`）は、引数の型に値の自由変数を許さない。
/// 欄の篩が前の欄を読んでよいのは、record 全体の篩 `RecordDecl.refinement` へ移す
/// 頂上の層だけである（`S/Basic.lean` の `RecordDecl.conDecl` が `fieldBase` を使う）。
/// 内側の位置（関数型の引数・結果、型引数、`Reference` の要素など）の篩が前の欄を
/// 読むと、宣言の契約を構築・更新・照合のどの経路でも確かめられなくなる。
/// この形を断って、処理系が受理した比較対象を Lean の実入口でも受理するという P1 を保つ
/// （設計書 02-05「Position checks」、07-04「Scope of the formalization with refinements」）。
fn base_reads_earlier_field(ty: &Ty) -> bool {
    escapes_value_binders(field_base(ty), 0)
}

/// 型の中の値の変数が、この型自身が束縛しない値（前の欄）を読むか。
/// `depth` はこの位置までに束縛された値の数である。
fn escapes_value_binders(ty: &Ty, depth: u32) -> bool {
    match ty {
        Ty::Con(_, args, _) | Ty::App(_, args) => args
            .iter()
            .any(|argument| escapes_value_binders(argument, depth)),
        // 関数型の引数は外側から順に文脈へ積まれる（`Decls::function_type`）。
        // 結果と効果の失敗型は全ての引数の下にある。
        Ty::Fn(function) => {
            for (index, parameter) in function.params.iter().enumerate() {
                let offset = u32::try_from(index).unwrap_or(u32::MAX);
                if escapes_value_binders(parameter, depth.saturating_add(offset)) {
                    return true;
                }
            }
            let count = u32::try_from(function.params.len()).unwrap_or(u32::MAX);
            let inner = depth.saturating_add(count);
            escapes_value_binders(&function.ret, inner)
                || function
                    .effects
                    .failures
                    .iter()
                    .any(|failure| escapes_value_binders(failure, inner))
        }
        // 篩の述語は自己（番号 0）を一つ束縛する。
        Ty::Refined(refined) => {
            escapes_value_binders(refined.base(), depth)
                || pred_escapes_value_binders(refined.pred(), depth.saturating_add(1))
        }
        Ty::Param(_) | Ty::Rigid { .. } => false,
    }
}

/// 述語の中の値の変数が `depth` 個より外の束縛を読むか。
fn pred_escapes_value_binders(pred: &refine::Pred, depth: u32) -> bool {
    use refine::{Pred, Term, TermVar};
    let mut preds = vec![pred];
    let mut terms: Vec<&Term> = Vec::new();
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
            Term::Var(TermVar::Bound(index)) => {
                if *index >= depth {
                    return true;
                }
            }
            // 宣言の型に本体の局所や呼び出しの引数のスロットは現れない。
            // 現れたら外の値を読む形として断る（安全側）。
            Term::Var(TermVar::Local(_) | TermVar::ArgSlot { .. }) => return true,
            Term::ListValue(items) => terms.extend(items.iter().flatten()),
            Term::MapValue { keys, values } => {
                terms.extend(keys.iter().flatten());
                terms.extend(values.iter().flatten());
            }
            Term::SetValue(items) => terms.extend(items.iter().flatten()),
            Term::App {
                arguments: items, ..
            } => terms.extend(items.iter().flatten()),
            Term::DataValue { fields, .. } => terms.extend(fields.iter().flatten()),
            Term::Field(_, inner)
            | Term::Measure(_, inner)
            | Term::Neg(inner)
            | Term::Scale(_, inner) => terms.push(inner),
            Term::Add(left, right) => {
                terms.push(left);
                terms.push(right);
            }
            Term::Integer(_)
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
    false
}

/// 欄の型の篩を内側から順に集める。番号 0 は欄自身、j+1 は j 個前の欄である。
fn collect_field_preds(ty: &Ty, out: &mut Vec<refine::Pred>) {
    if let Ty::Refined(refined) = ty {
        collect_field_preds(refined.base(), out);
        out.push(refined.pred().clone());
    }
}

/// 欄の篩を record 全体の値の欄の観測へ移した述語。番号 0 は record 全体、
/// 1 以降は record の外の値である。
fn record_refinement(data: BindingId, fields: &[Ty]) -> refine::Pred {
    let mut preds = Vec::new();
    for (i, ty) in fields.iter().enumerate() {
        let mut field_preds = Vec::new();
        collect_field_preds(ty, &mut field_preds);
        for pred in field_preds {
            let mut images = Vec::with_capacity(i.saturating_add(1));
            for k in 0..=i {
                let index = i.saturating_sub(k);
                let Some(field) = fields.get(index) else {
                    images.push(None);
                    continue;
                };
                let sort = value_parameter_sort(field_base(field));
                images.push(sort.map(|sort| {
                    refine::Term::Field(
                        FieldRef {
                            owner: data,
                            constructor: data,
                            position: u32::try_from(index).unwrap_or(u32::MAX),
                            result: sort,
                        },
                        Box::new(refine::Term::Var(TermVar::Bound(0))),
                    )
                }));
            }
            let env = refine::ValueEnv {
                images,
                shift_rest: 1,
            };
            preds.push(pred.bind(&env));
        }
    }
    preds
        .into_iter()
        .rev()
        .fold(refine::Pred::True, |acc, pred| refine::Pred::and(pred, acc))
}

/// 前の欄を参照する欄の宣言の位置。欄の型を前の欄の値のスロットへ写した形が
/// 元の型と違えば、その欄は前の欄を参照する。
fn dependent_field_positions(field_types: &[Ty]) -> Vec<u32> {
    let mut dependent = Vec::new();
    for (position, ty) in field_types.iter().enumerate() {
        if position == 0 {
            continue;
        }
        let declared = crate::typeck::context::substitute(ty, &[], &[]);
        let bound = crate::typeck::calls::bind_parameter(NodeId(0), position, &declared);
        if bound != declared
            && let Ok(position) = u32::try_from(position)
        {
            dependent.push(position);
        }
    }
    dependent
}

/// 構成子の判定の関数の結果の篩。結果（番号 0）が true であることと、
/// 引数（番号 1）の構成子が c であることが一致する。
fn tester_pred(constructor: BindingId) -> refine::Pred {
    let is_true = refine::Pred::Compare {
        sort: Sort::Boolean,
        op: refine::Comparison::Eq,
        left: refine::Term::Var(TermVar::Bound(0)),
        right: refine::Term::Boolean(true),
    };
    let is_constructor = refine::Pred::ConstructorIs {
        value: refine::Term::Var(TermVar::Bound(1)),
        constructor: refine::ConName::declared(constructor),
    };
    refine::Pred::Or(
        Box::new(refine::Pred::And(
            Box::new(is_true.clone()),
            Box::new(is_constructor.clone()),
        )),
        Box::new(refine::Pred::And(
            Box::new(refine::Pred::Not(Box::new(is_true))),
            Box::new(refine::Pred::Not(Box::new(is_constructor))),
        )),
    )
}

fn sort_label(sort: &Sort) -> &'static str {
    match sort {
        Sort::Integer => "Integer",
        Sort::Character => "Character",
        Sort::Float64 => "Float",
        Sort::Float32 => "Float32",
        Sort::Decimal => "Decimal",
        Sort::Boolean => "Boolean",
        Sort::Unit => "Unit",
        Sort::String => "String",
        Sort::List => "List",
        Sort::Bytes => "Bytes",
        Sort::Map => "Map",
        Sort::Set => "Set",
        Sort::Data => "data",
        Sort::Target(crate::types::scope::Kind::Path) => "Scope.PathIn",
        Sort::Target(crate::types::scope::Kind::Host) => "host",
        Sort::Target(crate::types::scope::Kind::Endpoint) => "Http.RequestIn",
    }
}

fn width_of_builtin(id: B) -> Option<B> {
    match id {
        B::INTEGER
        | B::INTEGER8
        | B::INTEGER16
        | B::INTEGER32
        | B::BYTE
        | B::UNSIGNED_INTEGER16
        | B::UNSIGNED_INTEGER32
        | B::UNSIGNED_INTEGER64 => Some(id),
        _ => None,
    }
}

/// 宣言の段の文脈。T1〜T3 が宣言を追加・検査するための共通の入口。
pub(super) struct Decls<'a> {
    pub modules: &'a ModuleTable,
    pub proof_limits: Option<&'a crate::pipeline::ProofLimits>,
    pub record_attempts: bool,
    /// コードの探索の検査（`benitoite ide`）か。真なら、本体の検査の終わりに型の決まらなかった式の表を作る
    pub ide: bool,
    /// コードの探索の検査だけ: 最後の `parameters` が型の制約（`Scheme::class_constraints`）を積んだ順の、
    /// 制約に書いた型クラスの名前の位置。ほかの検査では空のまま
    pub ide_constraint_spans: Vec<Span>,
    /// 本体ごとの時間を記録する（設計書 02-05「Check profiling」）。`None` なら時計を読まない
    pub timer: Option<&'a crate::pipeline::check_profile::CheckTimer<'a>>,
    /// 候補の結合を試す本体の束縛（候補の探査の回でだけ渡す）。
    pub candidate_bindings: std::collections::HashSet<BindingId>,
    pub candidate_probe: bool,
    pub fixed_join_guides:
        std::sync::Arc<std::collections::HashMap<crate::base::NodeId, super::infer::ITy>>,
    /// 推論で決めた型（本体の生成で使う）。
    pub fixed_inference: std::sync::Arc<super::inference::FixedInference>,
    /// 推論を試した本体の診断の案内の材料。
    pub inference_guidance: std::sync::Arc<super::inference::InferenceGuidance>,
    /// 推論の型を持つ本体（ラムダの `return` で値の関係を残す本体）。
    pub inference_relation_definitions: std::collections::HashSet<BindingId>,
    pub asts: &'a [Module],
    pub handler_syntax: BodyNodeMap<&'a HandleExpr>,
    pub sources: &'a SourceTable,
    pub resolved: &'a ResolveOutput,
    /// 名前解決の出力の逆引きの表。`Decls::new` で一度だけ作る。
    pub index: super::resolved_index::ResolvedIndex<'a>,
    pub out: TypeckOutput,
    pub(super) predicate_pattern_constants:
        std::cell::RefCell<crate::base::NodeMap<std::sync::Arc<str>>>,
    pub checked_args: super::checked_args::CheckedArgsState,
    pub interval: super::interval::AnalysisState<'a>,
    pub scope_inputs: super::scope::Inputs,
    pub scope_analyses: Vec<super::scoped_calls::ScopedCalls>,
    /// 宣言の検査を終えた後の本体間で共有する、読み取り専用の実装索引。
    pub impl_index: Option<std::rc::Rc<super::traits::ImplTable>>,
    pub const_origins: BindingMap<BTreeSet<BindingId>>,
    pub diagnostics: Vec<Diagnostic>,
    pub scopes: BTreeMap<NodeId, Scope>,
    pub invalid: BTreeSet<BindingId>,
    /// キャッシュ済みの誤った別名の使用も、宣言と本体の注釈を誤りの型にするために数える。
    pub invalid_alias_uses: usize,
    /// 変換中のラムダの結果型の位置。値引数の欠けた別名の診断で、括弧で囲む書き方を示すために使う
    /// （設計書 01-02「Lambdas」）。
    pub lambda_result: Option<Span>,
    /// 型構成子のない対象への誤った実装から、同じ型クラスの E0705 を派生させない。
    pub invalid_impl_targets: BTreeSet<BindingId>,
    /// 型クラスの束縛から引数の種類を引く表。関数のシグネチャの検査は型クラスの表を作る前に走るので、`Decls::new` で全モジュールの宣言から一度だけ作る。
    pub trait_param_kinds: BindingMap<ParamKind>,
    /// 定数の束縛から本体の式を引く表。パターンの位置の定数式を本体から評価するときに使う。
    /// `Decls::new` で全モジュールの定数宣言から一度だけ作る。
    pub const_bodies: BindingMap<&'a Expr>,
    /// 本体の注釈の中で、その場では正しさを決められなかったパターン。
    pub(super) pending_patterns: Vec<PendingPattern>,
    checked_records: [Option<BindingId>; 3],
    aliases: BindingMap<AliasDecl>,
    alias_types: BindingMap<Ty>,
    alias_value_sorts: BindingMap<Vec<Sort>>,
    /// 入れ子の関数型の引数の名前の位置から、その束縛への表。
    function_type_bindings: HashMap<Span, BindingId>,
    expanding: BTreeSet<BindingId>,
    ty_recursion: usize,
    type_limit: bool,
    pub alias_spans: Vec<Span>,
}

pub(super) fn unit() -> Ty {
    Ty::Con(
        TyCon::Builtin(B::UNIT),
        vec![],
        crate::types::builtin::RangeIndex::TOP,
    )
}
pub(super) fn basic(id: B) -> Ty {
    Ty::Con(
        TyCon::Builtin(id),
        vec![],
        crate::types::builtin::RangeIndex::TOP,
    )
}
pub(super) fn scheme(params: Vec<Ty>, ret: Ty) -> Scheme {
    Scheme {
        no_fail: vec![],
        param_names: crate::base::parameter_names::positional_names(params.len()),
        type_params: vec![],
        effect_params: vec![],
        class_constraints: vec![],
        params,
        ret,
        effects: EffectSet::empty(),
        wrote_io_all: false,
    }
}

impl<'a> Decls<'a> {
    pub(super) fn new(
        modules: &'a ModuleTable,
        asts: &'a [Module],
        sources: &'a SourceTable,
        resolved: &'a ResolveOutput,
    ) -> Self {
        // 最初の check_parameters より前に、後方と別モジュールの宣言も引けるようにする。
        let mut trait_param_kinds = BindingMap::default();
        let mut const_bodies: BindingMap<&'a Expr> = BindingMap::default();
        for top in asts.iter().flat_map(|ast| &ast.decls) {
            match &top.item {
                Item::Trait(t) => {
                    if let Some(binding) = resolved.decls.get(t.id) {
                        trait_param_kinds.insert(*binding, super::traits::kind(&t.param));
                    }
                }
                Item::Const(c) => {
                    if let Some(binding) = resolved.decls.get(c.id) {
                        const_bodies.insert(*binding, &c.value);
                    }
                }
                Item::Fn(_)
                | Item::Impl(_)
                | Item::Data(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Record(_)
                | Item::Effect(_)
                | Item::Error(_) => {}
            }
        }
        let mut handler_syntax = BodyNodeMap::default();
        let mut collect = |expression: &'a Expr| {
            if let Expr::Handle(handle) = expression {
                handler_syntax.insert(handle.id, handle);
            }
        };
        for top in asts.iter().flat_map(|ast| &ast.decls) {
            match &top.item {
                Item::Fn(function) => {
                    if let Some(body) = &function.body {
                        super::consts::visit_block(body, &mut collect);
                    }
                }
                Item::Impl(implementation) => {
                    for function in &implementation.fns {
                        if let Some(body) = &function.decl.body {
                            super::consts::visit_block(body, &mut collect);
                        }
                    }
                }
                Item::Const(constant) => super::consts::visit_expr(&constant.value, &mut collect),
                Item::Data(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Record(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Error(_) => {}
            }
        }
        let mut function_type_bindings = HashMap::new();
        for (id, binding) in resolved.bindings.iter() {
            if matches!(binding.kind, BindingKind::Local(LocalKind::Param))
                && let Some(span) = binding.span
            {
                function_type_bindings.entry(span).or_insert(id);
            }
        }
        Self {
            modules,
            proof_limits: None,
            record_attempts: false,
            ide: false,
            ide_constraint_spans: Vec::new(),
            timer: None,
            candidate_bindings: std::collections::HashSet::new(),
            candidate_probe: false,
            fixed_join_guides: std::sync::Arc::new(std::collections::HashMap::new()),
            fixed_inference: std::sync::Arc::new(super::inference::FixedInference::default()),
            inference_guidance: std::sync::Arc::new(super::inference::InferenceGuidance::default()),
            inference_relation_definitions: std::collections::HashSet::new(),
            asts,
            handler_syntax,
            sources,
            resolved,
            index: super::resolved_index::ResolvedIndex::new(resolved),
            out: TypeckOutput::default(),
            predicate_pattern_constants: std::cell::RefCell::default(),
            checked_args: super::checked_args::CheckedArgsState::default(),
            interval: super::interval::AnalysisState::new(asts, modules, resolved),
            scope_inputs: super::scope::Inputs::default(),
            scope_analyses: Vec::new(),
            impl_index: None,
            const_origins: BindingMap::default(),
            diagnostics: vec![],
            scopes: BTreeMap::new(),
            invalid: BTreeSet::new(),
            invalid_alias_uses: 0,
            lambda_result: None,
            invalid_impl_targets: BTreeSet::new(),
            trait_param_kinds,
            const_bodies,
            pending_patterns: Vec::new(),
            checked_records: STANDARD_CHECKED_RECORD_NAMES.map(|name| resolved.stdlib(name)),
            aliases: BindingMap::default(),
            alias_types: BindingMap::default(),
            alias_value_sorts: BindingMap::default(),
            function_type_bindings,
            expanding: BTreeSet::new(),
            ty_recursion: 0,
            type_limit: false,
            alias_spans: Vec::new(),
        }
    }
}

impl Decls<'_> {
    /// 本体の所属・予算の不整合を、利用者の型の誤りとは区別する。
    pub(super) fn report_body_error(&mut self, error: crate::ir::InternalError) {
        self.diagnostics.push(internal_diagnostic(
            error.stage,
            &error.message,
            None,
            FaultThread::Stage,
        ));
    }

    pub fn binding(&self, node: NodeId) -> Option<BindingId> {
        self.resolved.decls.get(node).copied()
    }
    pub fn reference(&self, node: NodeId) -> Option<BindingId> {
        self.resolved.refs.get(node).copied()
    }
    pub fn diagnostic(&mut self, code: DiagCode, span: Span) {
        self.diagnostics
            .push(DiagBuilder::new(code).primary(span).build());
    }
    pub fn parameters(
        &mut self,
        params: &[TypeParamDecl],
        mut scope: Scope,
        mut s: Scheme,
        allowed: bool,
    ) -> (Scope, Scheme) {
        if self.ide {
            self.ide_constraint_spans.clear();
        }
        for p in params {
            let Some(id) = self.binding(p.id) else {
                continue;
            };
            match p.kind {
                TypeParamKind::Effect => {
                    let i = u32::try_from(s.effect_params.len()).unwrap_or(u32::MAX);
                    scope.effects.insert(id, i);
                    s.effect_params.push(p.name.text.clone());
                }
                TypeParamKind::Range(kind) => {
                    // 範囲パラメータは値の型パラメータではない。宣言の順に種類だけを
                    // 並べ、範囲の位置の添字からその番号を引く。
                    scope.ranges.push(kind);
                    scope.range_decls.push((p.name.text.clone(), p.name.span));
                }
                TypeParamKind::Value | TypeParamKind::Ctor { .. } => {
                    let i = u32::try_from(s.type_params.len()).unwrap_or(u32::MAX);
                    let kind = match p.kind {
                        TypeParamKind::Ctor { arity } => ParamKind::Ctor { arity },
                        TypeParamKind::Range(_) => {
                            // 外側の腕が範囲パラメータを断る。ここへ届いたら
                            // 積み重ねの対応が崩れているので、値を返さずに断る。
                            self.diagnostics.push(internal_diagnostic(
                                "check",
                                "range parameter reached a type parameter list",
                                None,
                                FaultThread::Stage,
                            ));
                            continue;
                        }
                        TypeParamKind::Value | TypeParamKind::Effect => ParamKind::Value,
                    };
                    let mut builtin = None;
                    for c in &p.constraints {
                        match c {
                            ConstraintRef::Builtin { kind, .. } => {
                                if builtin != Some(BuiltinConstraint::Key) {
                                    builtin = Some(*kind);
                                }
                            }
                            ConstraintRef::Class(c) => {
                                if let Some(class) = self.reference(c.id) {
                                    s.class_constraints
                                        .push(ClassConstraint { param: i, class });
                                    if self.ide {
                                        self.ide_constraint_spans.push(c.span);
                                    }
                                }
                            }
                        }
                    }
                    scope.params.insert(id, (i, kind));
                    s.type_params.push(TypeParamInfo {
                        name: p.name.text.clone(),
                        kind,
                        builtin,
                    });
                }
            }
        }
        super::traits::check_parameters(self, params, &scope, &s, allowed);
        (scope, s)
    }
    pub fn effect_name(&self, id: BindingId) -> Option<EffectName> {
        let binding = self.resolved.bindings.get(id)?;
        if let BindingKind::BuiltinEffect(e) = binding.kind {
            return Some(EffectName::Builtin(
                e,
                crate::types::builtin::RangeIndex::TOP,
            ));
        }
        let module = self.modules.get(binding.module)?;
        if matches!(module.kind, ModuleKind::Prelude | ModuleKind::Stdlib) {
            let path: Vec<_> = module.name.0.iter().skip(1).map(String::as_str).collect();
            if let Some(e) = find_builtin_effect(&path, &binding.name) {
                return Some(EffectName::Builtin(
                    e,
                    crate::types::builtin::RangeIndex::TOP,
                ));
            }
        }
        Some(EffectName::User(id, crate::types::builtin::RangeIndex::TOP))
    }

    pub(super) fn shadowed_prelude_type(&self, id: BindingId, span: Span) -> Option<&str> {
        let binding = self.resolved.bindings.get(id)?;
        let name = binding.name.as_str();
        self.is_shadowed_prelude_type(binding.module, name, span)
            .then_some(name)
    }

    fn is_shadowed_prelude_type(&self, module: ModuleId, name: &str, span: Span) -> bool {
        // 修飾して書く別モジュールの型は、この位置の prelude を隠さない（設計書 02-04「Name lookup」）。
        usize::try_from(module.0)
            .ok()
            .and_then(|index| self.asts.get(index))
            .is_some_and(|ast| ast.file == span.file)
            && self.modules.get(module).is_some_and(|m| {
                matches!(
                    m.kind,
                    ModuleKind::Entry | ModuleKind::User | ModuleKind::Package
                )
            })
            && (matches!(name, "Unit" | "State")
                || crate::prelude::STDLIB
                    .iter()
                    .any(|m| m.prelude && m.path == [name]))
    }

    pub(super) fn prelude_type_in<'a>(&'a self, types: &[&Ty], span: Span) -> Option<&'a str> {
        let (expected, found) = (types.first()?, types.get(1)?);
        for (user, standard) in [(expected, found), (found, expected)] {
            let mut pending = vec![*user];
            while let Some(ty) = pending.pop() {
                if let Ty::Con(TyCon::Adt(id), _, _) = ty
                    && let Some(adt) = self.out.adts.get(*id)
                    && self.is_shadowed_prelude_type(adt.module, &adt.name, span)
                    && self.contains_prelude_type(standard, &adt.name)
                {
                    return Some(&adt.name);
                }
                Self::push_type_children(ty, &mut pending);
            }
        }
        None
    }
    fn contains_prelude_type(&self, ty: &Ty, name: &str) -> bool {
        let mut pending = vec![ty];
        while let Some(ty) = pending.pop() {
            if let Ty::Con(con, _, _) = ty {
                let same = match con {
                    TyCon::External(_) => false,
                    TyCon::Builtin(id) => {
                        id.def().is_some_and(|def| def.name == name)
                            || find_builtin_type(&[name], name) == Some(*id)
                    }
                    TyCon::Adt(id) => self.out.adts.get(*id).is_some_and(|adt| {
                        adt.name == name
                            && self
                                .modules
                                .get(adt.module)
                                .is_some_and(|m| m.kind == ModuleKind::Prelude)
                    }),
                };
                if same {
                    return true;
                }
            }
            Self::push_type_children(ty, &mut pending);
        }
        false
    }
    fn push_type_children<'t>(ty: &'t Ty, pending: &mut Vec<&'t Ty>) {
        match ty {
            Ty::Con(_, args, _) | Ty::App(_, args) => pending.extend(args.iter().rev()),
            Ty::Fn(f) => {
                pending.extend(&f.effects.failures);
                pending.push(&f.ret);
                pending.extend(f.params.iter().rev());
            }
            // 篩は値の表現を変えず、子は基の型にだけある。
            Ty::Refined(r) => pending.push(r.base()),
            Ty::Param(_) | Ty::Rigid { .. } => {}
        }
    }
    pub(super) fn uses_with_values(
        &mut self,
        uses: Option<&UsesList>,
        scope: &Scope,
        values: Option<&ValueContext>,
    ) -> (EffectSet, bool) {
        let declared = self.declared_uses(uses, scope, false, values);
        (declared.effects, declared.wrote_io_all)
    }
    fn declared_uses(
        &mut self,
        uses: Option<&UsesList>,
        scope: &Scope,
        file: bool,
        values: Option<&ValueContext>,
    ) -> EffectiveEffects {
        let mut declared = EffectiveEffects::default();
        let mut result = EffectSet::empty();
        let mut all = false;
        let mut variables = 0_u32;
        if let Some(uses) = uses {
            super::effects::check_uses(self, uses, scope);
            for (i, e) in uses.effects.iter().enumerate() {
                let Some(id) = self.reference(e.id) else {
                    continue;
                };
                let failure = Some(id) == self.resolved.stdlib("Benitoite.Failure.Fail");
                let count = e.args.as_ref().map_or(0, Vec::len);
                // 範囲パラメータを持つ効果は、角括弧の名前を範囲の変数として読む。
                // `File.Read[R]` は型引数の位置に届くので、型引数として読まずに
                // 範囲の変数へ写す。読めない引数は今までどおり E0513 にする。
                let range_index = if failure {
                    None
                } else {
                    self.effect_range_index(e)
                };
                if !failure && e.scope.is_some() && range_index.is_none() {
                    // 範囲の群を解けなかったときに、効果の既定の TOP を残すと
                    // 宣言した範囲より広い権限として受理してしまう。
                    self.diagnostics.push(internal_diagnostic(
                        "check",
                        "scoped effect group has no range index",
                        None,
                        FaultThread::Stage,
                    ));
                    continue;
                }
                if (failure && count != 1)
                    || (!failure && e.args.is_some() && range_index.is_none())
                {
                    // 名前解決と同じ文にする。範囲パラメータの名前は、この宣言の範囲
                    // パラメータの表から引く。
                    let range = e.args.iter().flatten().find_map(|arg| {
                        let TypeExpr::Named(named) = arg else {
                            return None;
                        };
                        let [name] = named.path.as_slice() else {
                            return None;
                        };
                        scope
                            .range_decls
                            .iter()
                            .find(|(param, _)| *param == name.text)
                            .map(|(param, span)| (param.clone(), Some(*span)))
                    });
                    self.diagnostics
                        .push(crate::resolve::effect_arguments_diagnostic(
                            e, failure, range,
                        ));
                    continue;
                }
                let mut atom = EffectSet::empty();
                if failure {
                    if let Some(ty) = e.args.as_ref().and_then(|a| a.first()) {
                        let ty = self.ty_with_values(ty, scope, values);
                        if result.failures.contains(&ty) {
                            super::effects::duplicate_use(self, uses, i);
                        }
                        atom.insert_failure(ty);
                    }
                } else if let Some(index) = scope.effects.get(id) {
                    variables = variables.saturating_add(1);
                    atom.insert_var(EffVar(*index));
                } else if let Some(mut name) = self.effect_name(id) {
                    if let Some(index) = range_index {
                        // 範囲付きの組み込みのエフェクトは、位置の求める種類を
                        // 名前が持つ。範囲変数の種類が合わなければ、範囲の実引数
                        // の誤りの既存の E0520 で断る（設計書 02-05「Representation of types and
                        // effects」）。利用者のエフェクトの原子は範囲を持たないので、
                        // ここで照らす相手がない。
                        if let EffectName::Builtin(effect, _) = &name
                            && let Some(expected) = effect.scope_kind()
                        {
                            let span = if let Some(args) = &e.args {
                                args.first().map_or(e.span, TypeExpr::span)
                            } else if let Some(scope_args) = &e.scope {
                                scope_args.element_span()
                            } else {
                                e.span
                            };
                            self.check_range_variable_kind(
                                &e.path,
                                expected,
                                index.clone(),
                                span,
                                scope,
                            );
                        }
                        match &mut name {
                            EffectName::Builtin(_, scope) | EffectName::User(_, scope) => {
                                *scope = index
                            }
                        }
                    }
                    if name
                        == EffectName::Builtin(
                            BuiltinEffectId::IO_ALL,
                            crate::types::builtin::RangeIndex::TOP,
                        )
                    {
                        all = true;
                        for (i, e) in BUILTIN_EFFECTS.iter().enumerate() {
                            if e.in_io_all
                                && let Ok(i) = u16::try_from(i)
                            {
                                atom.insert_name(EffectName::Builtin(
                                    BuiltinEffectId(i),
                                    crate::types::builtin::RangeIndex::TOP,
                                ));
                            }
                        }
                    } else {
                        atom.insert_name(name);
                    }
                }
                result = result.union(&atom);
                declared.origins.push(EffectOrigin {
                    effects: atom,
                    name: e
                        .path
                        .iter()
                        .map(|n| n.text.as_str())
                        .collect::<Vec<_>>()
                        .join("."),
                    span: e.span,
                    file,
                });
            }
            if variables > 1 {
                self.diagnostic(DiagCode::E0417, uses.span);
            }
        }
        if let Some(uses) = uses {
            self.check_failure_types(&result, scope, uses.span, None);
        }
        declared.effects = result;
        declared.wrote_io_all = all;
        declared
    }
    fn check_failure_types(
        &mut self,
        result: &EffectSet,
        scope: &Scope,
        span: Span,
        individual: Option<Span>,
    ) {
        if result.failures.len() > 1 {
            let mut type_names = vec![String::new(); scope.params.iter().count()];
            for (id, (index, _)) in scope.params.iter() {
                if let Some(name) = self.resolved.bindings.get(id)
                    && let Some(slot) = usize::try_from(*index)
                        .ok()
                        .and_then(|i| type_names.get_mut(i))
                {
                    *slot = name.name.clone();
                }
            }
            // 範囲変数も宣言の名前で示し、`[_]` にしない（設計書 02-10「Displaying types」）。
            let range_names: Vec<String> = scope
                .range_decls
                .iter()
                .map(|(name, _)| name.clone())
                .collect();
            let names = TyNames {
                bindings: &self.resolved.bindings,
                adts: &self.out.adts,
                effects: &self.out.effects,
                type_params: &type_names,
                effect_params: &[],
                range_params: &range_names,
                clause_ranges: &[],
            };
            let expected = result
                .failures
                .first()
                .map(|t| t.show(&names))
                .unwrap_or_default();
            let found = result
                .failures
                .get(1)
                .map(|t| t.show(&names))
                .unwrap_or_default();
            let mut diagnostic = DiagBuilder::new(DiagCode::E0514)
                .primary(span)
                .arg("expected", expected)
                .arg("found", found)
                .help("convert");
            if let Some(span) = individual {
                diagnostic = diagnostic.secondary(span, "individual");
            }
            self.diagnostics.push(diagnostic.build());
        }
    }
    pub fn ty(&mut self, expr: &TypeExpr, scope: &Scope) -> Ty {
        // implement の対象の型は値の引数を持たない。空の文脈で読み、篩が書かれて
        // いたら宣言の段で E0479 として断る（`check_impl_targets`）。
        let values = ValueContext::default();
        self.ty_with_values(expr, scope, Some(&values))
    }

    /// 値の束縛を引ける位置の型を変換する。`None` は値の文脈を持たない型の位置で、
    /// 空の文脈として自己（と内側の篩の束縛）だけを引く。
    #[inline(never)]
    pub(super) fn ty_with_values(
        &mut self,
        expr: &TypeExpr,
        scope: &Scope,
        values: Option<&ValueContext>,
    ) -> Ty {
        if self.type_limit {
            return unit();
        }
        // 型の構文を辿る再帰も制限する。別名の依存は先に繰り返しで辿り、
        // キャッシュを作るので、宣言の数には比例しない（02-03「Nesting depth」）。
        if self.ty_recursion == MAX_TYPE_DEPTH {
            return self.type_depth_exceeded(expr);
        }
        self.ty_recursion = self.ty_recursion.saturating_add(1);
        let ty = self.ty_inner(expr, scope, values);
        self.ty_recursion = self.ty_recursion.saturating_sub(1);
        if self.type_limit { unit() } else { ty }
    }
    /// 入れ子の上限に達したときだけ通る。診断の組み立てを型の入れ子の一段ごとの
    /// 枠に含めない（設計書 02-01「Function calls and the language implementation stack」）。
    #[cold]
    #[inline(never)]
    fn type_depth_exceeded(&mut self, expr: &TypeExpr) -> Ty {
        self.type_limit(TypeLimit::Depth, expr.span());
        unit()
    }
    fn type_limit(&mut self, limit: TypeLimit, span: Span) {
        if !self.type_limit {
            self.diagnostics.push(limit.diagnostic(span));
            self.type_limit = true;
        }
    }
    #[inline(never)]
    fn ty_inner(&mut self, expr: &TypeExpr, scope: &Scope, values: Option<&ValueContext>) -> Ty {
        match expr {
            TypeExpr::Paren(t) => self.ty_with_values(&t.inner, scope, values),
            TypeExpr::Refined(t) => self.refined_type(t, scope, values),
            TypeExpr::Error(_) => unit(),
            TypeExpr::Fn(f) => self.function_type(f, scope, values),
            TypeExpr::Named(t) => self.named(t, scope, values),
        }
    }
    /// 篩型の変換を別の関数に置き、型の構文を辿る関数の枠を大きくしない。
    /// 値の文脈の無い位置の空の文脈もここで作る。`ty_inner` に置くと、破棄を伴う
    /// 局所が型の入れ子の一段ごとの枠に加わる（設計書 02-01「Function calls and the
    /// language implementation stack」）。
    #[inline(never)]
    fn refined_type(
        &mut self,
        t: &RefinedType,
        scope: &Scope,
        values: Option<&ValueContext>,
    ) -> Ty {
        let empty = ValueContext::default();
        let values = values.unwrap_or(&empty);
        let base = self.ty_with_values(&t.base, scope, Some(values));
        if self.type_limit {
            return unit();
        }
        let Some(binder) = self.binding(t.id) else {
            self.diagnostics.push(internal_diagnostic(
                "check",
                "refinement binder has no binding",
                None,
                FaultThread::Stage,
            ));
            return unit();
        };
        let inner = values.with_binding(binder, base.clone());
        let pattern_spans = std::cell::RefCell::new(Vec::<(Term, Span)>::new());
        let result = {
            let names = TermContext {
                values: &inner,
                resolved: self.resolved,
                adts: &self.out.adts,
                decls: Some(&*self),
                record: Some(&self.predicate_pattern_constants),
                pattern_spans: Some(&pattern_spans),
            };
            super::refine_lower::predicate(&self.index, &names, &t.pred)
        };
        match result {
            Ok(pred) => {
                let unproved = if crate::proof::regex::pred_mentions_regex(&pred) {
                    let facts = super::pattern_validity::PatternFacts {
                        context: inner.pattern_facts(),
                        values: &inner,
                    };
                    super::pattern_validity::unproved_patterns(&pred, &facts)
                } else {
                    Vec::new()
                };
                if !unproved.is_empty() {
                    let terms: Vec<Term> = unproved.iter().map(|(term, _)| term.clone()).collect();
                    let order_hint = super::pattern_validity::order_hint_needed(&pred, &terms);
                    let spans = pattern_spans.borrow();
                    let mut emitted = BTreeSet::new();
                    let mut immediate = false;
                    for (term, assumed) in unproved {
                        if !emitted.insert(term.clone()) {
                            continue;
                        }
                        let span = spans
                            .iter()
                            .find(|(candidate, _)| candidate == &term)
                            .map_or_else(|| t.pred.span(), |(_, span)| *span);
                        if super::pattern_validity::term_mentions_local(&term) {
                            let assumed = assumed
                                .into_iter()
                                .filter(|pred| !super::pattern_validity::pred_has_bound(pred))
                                .collect();
                            self.pending_patterns.push(PendingPattern {
                                term,
                                span,
                                assumed,
                                order_hint,
                            });
                        } else {
                            let diagnostic = super::pattern_validity::unproved_pattern_diagnostic(
                                Some(self),
                                span,
                                &BTreeSet::new(),
                                false,
                                order_hint,
                            );
                            self.diagnostics.push(diagnostic);
                            immediate = true;
                        }
                    }
                    if immediate {
                        return unit();
                    }
                }
                Ty::refined(base, refine::BinderName(t.binder.text.clone()), pred)
            }
            Err(diagnostic) => {
                self.diagnostics.push(*diagnostic);
                unit()
            }
        }
    }
    /// 入れ子の関数型の引数の束縛を、宣言の名前の位置から引く。名前解決は関数型の
    /// 引数にソース上のノードを持たないため、引数の名前の位置を目印にする。
    fn function_type_parameter_binding(&self, name: &Name) -> Option<BindingId> {
        self.function_type_bindings.get(&name.span).copied()
    }

    // 関数型だけに要る効果と予算の枠を、名前付きの型の各再帰段に積まない
    // （設計書 02-01「Function calls and the language implementation stack」）。
    #[inline(never)]
    fn function_type(&mut self, f: &FnType, scope: &Scope, values: Option<&ValueContext>) -> Ty {
        let mut budget = TypeBudget::default();
        if let Err(limit) = budget.enter(1) {
            self.type_limit(limit, f.span);
            return unit();
        }
        let mut inner = values.cloned().unwrap_or_default();
        let mut params = Vec::new();
        for (index, t) in f.params.iter().enumerate() {
            let ty = self.ty_with_values(t, scope, Some(&inner));
            if self.type_limit {
                return unit();
            }
            if let Err(limit) = budget.substituted(&ty, &[], 2) {
                self.type_limit(limit, t.span());
                return unit();
            }
            params.push(ty.clone());
            let Some(name) = f.param_names.get(index) else {
                self.diagnostics.push(internal_diagnostic(
                    "check",
                    "function type parameter name is missing",
                    None,
                    FaultThread::Stage,
                ));
                return unit();
            };
            let Some(binding) = self.function_type_parameter_binding(name) else {
                self.diagnostics.push(internal_diagnostic(
                    "check",
                    "function type parameter has no binding",
                    None,
                    FaultThread::Stage,
                ));
                return unit();
            };
            inner = inner.with_binding(binding, ty.clone());
        }
        let ret = self.ty_with_values(&f.ret, scope, Some(&inner));
        if self.type_limit {
            return unit();
        }
        if let Err(limit) = budget.substituted(&ret, &[], 2) {
            self.type_limit(limit, f.ret.span());
            return unit();
        }
        let (effects, _) = self.uses_with_values(f.uses.as_ref(), scope, Some(&inner));
        for error in &effects.failures {
            if let Err(limit) = budget.substituted(error, &[], 2) {
                self.type_limit(limit, f.span);
                return unit();
            }
        }
        Ty::Fn(Box::new(FnTy {
            param_names: f.param_names.iter().map(|n| n.text.clone()).collect(),
            params,
            ret,
            effects,
        }))
    }
    /// 宣言と重複検査で、原子の範囲の添字を同じ規則で読む。
    /// 読めない引数を Top にすると別の原子と同一視するため、None のまま返す。
    pub(super) fn effect_range_index(
        &self,
        effect: &EffectRef,
    ) -> Option<crate::types::builtin::RangeIndex> {
        if let Some(args) = &effect.args {
            let [argument] = args.as_slice() else {
                return None;
            };
            self.range_index_from_type_arg(argument)
        } else if let Some(scope) = &effect.scope {
            self.range_index_from_scope(scope, effect.id)
        } else {
            Some(crate::types::builtin::RangeIndex::TOP)
        }
    }

    /// 範囲付きの型・効果の角括弧のうち、閉じた範囲の表に載っているものを返す。
    /// 名前だけの要素は、解決済みの範囲パラメータの束縛から番号を引く。
    fn range_index_from_scope(
        &self,
        scope: &ScopeArgs,
        node: NodeId,
    ) -> Option<crate::types::builtin::RangeIndex> {
        if let Some(range) = self.resolved.scopes.get(node) {
            return Some(crate::types::builtin::RangeIndex::fixed_expr(range.clone()));
        }
        self.range_index_from_scope_name(scope)
    }

    fn range_index_from_scope_name(
        &self,
        scope: &ScopeArgs,
    ) -> Option<crate::types::builtin::RangeIndex> {
        let [argument] = scope.selected() else {
            return None;
        };
        let ScopeArgKind::Name { id, .. } = &argument.kind else {
            return None;
        };
        let binding = self.reference(*id)?;
        let info = self.resolved.bindings.get(binding)?;
        let BindingKind::RangeParam { index, .. } = info.kind else {
            return None;
        };
        Some(crate::types::builtin::RangeIndex::var(index))
    }

    /// 範囲付きの型の型引数の位置に書いた名前が、宣言した範囲パラメータを指すかを調べる。
    fn range_index_from_type_arg(
        &self,
        argument: &TypeExpr,
    ) -> Option<crate::types::builtin::RangeIndex> {
        let TypeExpr::Named(name) = argument else {
            return None;
        };
        let binding = self.reference(name.id)?;
        let info = self.resolved.bindings.get(binding)?;
        let BindingKind::RangeParam { index, .. } = info.kind else {
            return None;
        };
        Some(crate::types::builtin::RangeIndex::var(index))
    }

    /// 範囲の位置に置いた範囲変数の種類が、その位置の求める種類と一致するかを
    /// 確かめる。位置の求める種類は、解決済みの標準の名前に付いた種類の表から
    /// 引く（設計書 02-05「Representation of types and effects」）。閉じた範囲と Top は、それ
    /// ぞれの解決の段が種類を確かめるので、ここでは変数だけを見る。違えば、範囲
    /// の実引数の誤りを報告する既存の E0520 で断る。
    fn check_range_variable_kind(
        &mut self,
        name: &[Name],
        expected: crate::types::scope::Kind,
        index: crate::types::builtin::RangeIndex,
        span: Span,
        scope: &Scope,
    ) -> bool {
        let Some(variable) = index.variable() else {
            return true;
        };
        let actual = usize::try_from(variable)
            .ok()
            .and_then(|variable| scope.ranges.get(variable))
            .copied();
        if actual == Some(expected) {
            return true;
        }
        let name = name
            .iter()
            .map(|part| part.text.as_str())
            .collect::<Vec<_>>()
            .join(".");
        let declared = usize::try_from(variable)
            .ok()
            .and_then(|variable| scope.range_decls.get(variable));
        match (actual, declared) {
            (Some(actual), Some((param, declaration))) => {
                self.range_variable_kind_error(&name, expected, actual, param, *declaration, span);
            }
            _ => self.range_kind_error(&name, expected, actual.map_or("scope", kind_label), span),
        }
        false
    }

    /// 型引数の中の篩・依存する関数型が、その型引数を書いた位置の局所の値を
    /// 参照するかを調べ、最初の参照の位置を返す。型引数の中の篩の束縛名と、
    /// 入れ子の関数型の自分の引数は局所の値ではない。
    fn alias_capture_span(&self, ty: &TypeExpr) -> Option<Span> {
        let bound = BTreeSet::new();
        self.capture_in_type(ty, &bound)
    }

    fn capture_in_type(&self, ty: &TypeExpr, bound: &BTreeSet<BindingId>) -> Option<Span> {
        match ty {
            TypeExpr::Named(named) => {
                for argument in &named.args {
                    if let Some(span) = self.capture_in_type(argument, bound) {
                        return Some(span);
                    }
                }
                for argument in named.value_args.as_deref().unwrap_or(&[]) {
                    if let Some(expression) = argument.expr()
                        && let Some(span) = self.capture_in_expr(expression, bound)
                    {
                        return Some(span);
                    }
                }
                None
            }
            TypeExpr::Fn(function) => {
                let mut local = bound.clone();
                for (index, param) in function.params.iter().enumerate() {
                    if let Some(span) = self.capture_in_type(param, &local) {
                        return Some(span);
                    }
                    if let Some(name) = function.param_names.get(index)
                        && let Some(binding) = self.function_type_parameter_binding(name)
                    {
                        local.insert(binding);
                    }
                }
                if let Some(span) = self.capture_in_type(&function.ret, &local) {
                    return Some(span);
                }
                if let Some(uses) = &function.uses {
                    for effect in &uses.effects {
                        if let Some(args) = &effect.args {
                            for argument in args {
                                if let Some(span) = self.capture_in_type(argument, &local) {
                                    return Some(span);
                                }
                            }
                        }
                    }
                }
                None
            }
            TypeExpr::Paren(paren) => self.capture_in_type(&paren.inner, bound),
            TypeExpr::Refined(refined) => {
                if let Some(span) = self.capture_in_type(&refined.base, bound) {
                    return Some(span);
                }
                let mut local = bound.clone();
                if let Some(binding) = self.binding(refined.id) {
                    local.insert(binding);
                }
                self.capture_in_expr(&refined.pred, &local)
            }
            TypeExpr::Error(_) => None,
        }
    }

    fn capture_in_expr(&self, expression: &Expr, bound: &BTreeSet<BindingId>) -> Option<Span> {
        // 欄の取り出しの呼び出しの頭は、値ではなく関数の参照である。
        // 欄の名前を直接書いた参照だけを局所の値として数える。
        let mut projected = BTreeSet::new();
        super::consts::visit_expr(expression, &mut |expr| {
            if let Expr::Call(call) = expr
                && let Expr::Name(name) = call.callee.as_ref()
                && let Some(binding) = self.resolved.refs.get(name.id).copied()
                && matches!(
                    self.resolved.bindings.get(binding).map(|info| &info.kind),
                    Some(BindingKind::Field { .. })
                )
            {
                projected.insert(name.id);
            }
        });
        let mut found = None;
        super::consts::visit_expr(expression, &mut |expr| {
            if found.is_some() {
                return;
            }
            let Expr::Name(name) = expr else {
                return;
            };
            if projected.contains(&name.id) {
                return;
            }
            let Some(binding) = self.resolved.refs.get(name.id).copied() else {
                return;
            };
            if bound.contains(&binding) || !self.is_local_value(binding) {
                return;
            }
            found = Some(name.span);
        });
        found
    }

    fn is_local_value(&self, binding: BindingId) -> bool {
        self.resolved.bindings.get(binding).is_some_and(|info| {
            matches!(
                info.kind,
                BindingKind::Local(_) | BindingKind::RefinementBinder | BindingKind::Field { .. }
            )
        })
    }

    /// 別名の適用を、型引数・範囲の実引数・値引数の順に展開する。本体は別名の
    /// 宣言の番号を持つ型として一度だけ作り、適用ごとに置換する。
    fn alias_type(
        &mut self,
        id: BindingId,
        t: &NamedType,
        scope: &Scope,
        values: Option<&ValueContext>,
    ) -> Ty {
        let Some(alias) = self.aliases.get(id).cloned() else {
            return unit();
        };
        self.alias_spans.push(t.span);
        let mut remaining = if alias.accepts_scope_group() {
            t.scope.as_deref().cloned()
        } else {
            None
        };
        // 範囲だけの群は名前解決が区切る。ほかの角括弧の群には、既に拒否して
        // いた入力の診断を保つため、先に従来の要素数を使う
        // （設計書 02-05「Declaration checks」）。
        let scope_count = if remaining.is_some() {
            alias.type_params.len()
        } else {
            t.scope.as_ref().map_or(0, |args| args.selected().len())
        };
        let found = t.args.len().saturating_add(scope_count);
        if !self.arity(
            id,
            &alias.name.text,
            u32::try_from(alias.type_params.len()).unwrap_or(u32::MAX),
            found,
            t.span,
            false,
        ) {
            return unit();
        }
        if t.scope.is_some() && remaining.is_none() {
            // 閉じた endpoint の二要素が型引数の不足を隠さないよう、従来の
            // 個数検査を通った場合も別々に照合する（設計書 02-05「Declaration checks」）。
            let range_params = alias
                .type_params
                .iter()
                .filter(|p| matches!(p.kind, TypeParamKind::Range(_)))
                .count();
            let type_params = alias.type_params.len().saturating_sub(range_params);
            let range_args = usize::from(self.resolved.scopes.get(t.id).is_some());
            if !self.arity(
                id,
                &alias.name.text,
                u32::try_from(type_params).unwrap_or(u32::MAX),
                t.args.len(),
                t.span,
                false,
            ) || !self.arity(
                id,
                &alias.name.text,
                u32::try_from(range_params).unwrap_or(u32::MAX),
                range_args,
                t.span,
                false,
            ) {
                return unit();
            }
        }
        let mut type_args = Vec::new();
        let mut type_arg_exprs = Vec::new();
        let mut range_args = Vec::new();
        let mut argument_index = 0_usize;
        for param in &alias.type_params {
            match param.kind {
                TypeParamKind::Range(kind) => {
                    if let Some(remaining) = &mut remaining {
                        let Some((actual, span)) = self.grouped_alias_index(remaining, kind) else {
                            self.diagnostics.push(internal_diagnostic(
                                "check",
                                "invalid alias scope group reached type checking",
                                None,
                                FaultThread::Stage,
                            ));
                            return unit();
                        };
                        if !self.check_range_variable_kind(
                            &t.path,
                            kind,
                            actual.clone(),
                            span,
                            scope,
                        ) {
                            return unit();
                        }
                        range_args.push(actual);
                    } else if let Some(scope_args) = &t.scope {
                        let Some(range) = self.resolved.scopes.get(t.id).cloned() else {
                            self.diagnostics.push(internal_diagnostic(
                                "check",
                                "alias range argument has no closed range",
                                None,
                                FaultThread::Stage,
                            ));
                            return unit();
                        };
                        let actual = crate::types::builtin::RangeIndex::fixed_expr(range);
                        if actual.range().is_none_or(|range| !range.fits_kind(kind)) {
                            self.range_kind_error(
                                &alias.name.text,
                                kind,
                                actual.range().map_or("scope", |range| {
                                    match range {
                                        crate::types::scope::expr::RangeExpr::Absolute(range) => {
                                            range.kind()
                                        }
                                        crate::types::scope::expr::RangeExpr::Based(..)
                                        | crate::types::scope::expr::RangeExpr::Secrets => {
                                            Some(crate::types::scope::Kind::Path)
                                        }
                                    }
                                    .map_or("scope", kind_label)
                                }),
                                scope_args.element_span(),
                            );
                            return unit();
                        }
                        range_args.push(actual);
                    } else {
                        let Some(argument) = t.args.get(argument_index) else {
                            self.diagnostics.push(internal_diagnostic(
                                "check",
                                "alias range argument is missing in type checking",
                                None,
                                FaultThread::Stage,
                            ));
                            return unit();
                        };
                        argument_index = argument_index.saturating_add(1);
                        let Some(actual) = self.range_index_from_type_arg(argument) else {
                            self.diagnostics.push(internal_diagnostic(
                                "check",
                                "alias range argument is not a range parameter",
                                None,
                                FaultThread::Stage,
                            ));
                            return unit();
                        };
                        let actual_kind = actual.variable().and_then(|variable| {
                            scope.ranges.get(usize::try_from(variable).ok()?).copied()
                        });
                        if actual_kind != Some(kind) {
                            let declared = actual
                                .variable()
                                .and_then(|variable| usize::try_from(variable).ok())
                                .and_then(|variable| scope.range_decls.get(variable));
                            match (actual_kind, declared) {
                                (Some(actual_kind), Some((param, declaration))) => self
                                    .range_variable_kind_error(
                                        &alias.name.text,
                                        kind,
                                        actual_kind,
                                        param,
                                        *declaration,
                                        argument.span(),
                                    ),
                                _ => self.range_kind_error(
                                    &alias.name.text,
                                    kind,
                                    actual_kind.map_or("scope", kind_label),
                                    argument.span(),
                                ),
                            }
                            return unit();
                        }
                        range_args.push(actual);
                    }
                }
                TypeParamKind::Value | TypeParamKind::Ctor { .. } | TypeParamKind::Effect => {
                    let Some(argument) = t.args.get(argument_index) else {
                        self.diagnostics.push(internal_diagnostic(
                            "check",
                            "alias type argument is missing in type checking",
                            None,
                            FaultThread::Stage,
                        ));
                        return unit();
                    };
                    argument_index = argument_index.saturating_add(1);
                    let ty = self.ty_with_values(argument, scope, values);
                    if self.type_limit {
                        return unit();
                    }
                    type_args.push(ty);
                    type_arg_exprs.push(argument);
                }
            }
        }
        if argument_index != t.args.len() || remaining.is_some_and(|args| !args.element.is_empty())
        {
            self.diagnostics.push(internal_diagnostic(
                "check",
                "alias argument count is inconsistent in type checking",
                None,
                FaultThread::Stage,
            ));
            return unit();
        }
        // 型引数が使う位置の局所の値を参照すると、別名の本体の関数型の引数や
        // 値引数の束縛の下へ置くときに値の番号が捕獲されることがある。自己完結した
        // 篩型・依存する関数型と、定数・関数だけを参照する形は捕獲しない。
        for argument in type_arg_exprs {
            let Some(span) = self.alias_capture_span(argument) else {
                continue;
            };
            let mut diagnostic = DiagBuilder::new(DiagCode::E0471).primary(span);
            if let Some(param) = alias.value_params.first() {
                diagnostic = diagnostic.secondary(param.name.span, "value");
            }
            // 値引数の無い別名には「値引数として渡す」手がかりが合わない。
            let help = if alias.value_params.is_empty() {
                "avoid_capture"
            } else {
                "pass_value"
            };
            self.diagnostics.push(diagnostic.help(help).build());
            return unit();
        }
        if !self.expanding.insert(id) {
            return unit();
        }
        if self.alias_types.get(id).is_none() {
            self.cache_alias(id, &alias);
        }
        self.expanding.remove(&id);
        if self.invalid.contains(&id) {
            self.invalid_alias_uses = self.invalid_alias_uses.saturating_add(1);
            return unit();
        }
        let Some(ty) = self.alias_types.get(id) else {
            return unit();
        };
        if let Err(limit) = TypeBudget::default().substituted(ty, &type_args, 1) {
            self.type_limit(limit, t.span);
            return unit();
        }
        // 型引数に含まれる使用箇所の範囲変数を置き換えないよう、先に別名の本体だけを
        // 具体化する。原子の順序と重複は署名の具体化と同じ処理で正規化する
        // （設計書 01-06「Type aliases (first release)」、02-05「Representation of types and effects」）。
        let Some(mapped) = ty.instantiate_indices(&range_args) else {
            self.diagnostics.push(internal_diagnostic(
                "check",
                "alias range argument has no image in a type",
                None,
                FaultThread::Stage,
            ));
            return unit();
        };
        let substituted = mapped.subst(
            &type_args.into_iter().map(TypeArg::Ty).collect::<Vec<_>>(),
            &[],
        );
        let Some(sorts) = self.alias_value_sorts.get(id).cloned() else {
            return unit();
        };
        let Some(images) = self.alias_value_images(&alias, &sorts, t, values) else {
            return unit();
        };
        substituted.bind_values(&refine::ValueEnv {
            images: images.into_iter().rev().map(Some).collect(),
            shift_rest: 0,
        })
    }

    fn grouped_alias_index(
        &self,
        remaining: &mut ScopeArgs,
        kind: crate::types::scope::Kind,
    ) -> Option<(crate::types::builtin::RangeIndex, Span)> {
        let argument = remaining.take_alias_argument(kind)?;
        let actual = match argument.normalize_alias_argument(kind).ok()? {
            Some(range) => crate::types::builtin::RangeIndex::fixed_expr(range),
            None => self.range_index_from_scope_name(&argument)?,
        };
        Some((actual, argument.element_span()))
    }

    /// 別名の値引数を、値引数の式から term へ写して宣言順の像にする。値引数の適用の
    /// 引数の形（一引数は位置指定も可、二引数以上は名前付き）と sort を確かめる。
    fn alias_value_images(
        &mut self,
        alias: &AliasDecl,
        sorts: &[Sort],
        t: &NamedType,
        values: Option<&ValueContext>,
    ) -> Option<Vec<refine::Term>> {
        let count = alias.value_params.len();
        let arguments = t.value_args.as_deref().unwrap_or(&[]);
        if arguments.len() != count {
            let name = t
                .path
                .iter()
                .map(|part| part.text.as_str())
                .collect::<Vec<_>>()
                .join(".");
            let mut diagnostic = DiagBuilder::new(DiagCode::E0402)
                .primary(t.span)
                .arg("expected", count.to_string())
                .arg("found", arguments.len().to_string())
                .arg("name", name);
            // ラムダの結果型では、名前の直後の丸括弧を本体として読むので、値引数を書くには
            // 型を括弧で囲む（設計書 01-02「Lambdas」）。
            if arguments.is_empty() {
                diagnostic = diagnostic.help(if self.lambda_result == Some(t.span) {
                    "lambda_result"
                } else {
                    "alias_args"
                });
            }
            // 主文は関数の呼び出しの数え方と同じ型板を、別名の値引数の語で言い換える。
            self.diagnostics
                .push(diagnostic.build_variant("alias_count"));
            return None;
        }
        let mut by_position = vec![None; count];
        if count == 1 {
            let argument = arguments.first()?;
            let position = match argument {
                Arg::Expr(_) => 0,
                Arg::Named(named) => self.alias_value_position(
                    alias,
                    &named.name.text,
                    t.span,
                    named.name.span,
                    alias
                        .value_params
                        .first()
                        .map(|param| param.name.text.as_str()),
                )?,
                Arg::Placeholder(_) => {
                    self.value_argument_placeholder(t.span);
                    return None;
                }
            };
            let Some(expression) = argument.expr() else {
                self.value_argument_placeholder(t.span);
                return None;
            };
            let Some(slot) = by_position.get_mut(position) else {
                self.diagnostics.push(internal_diagnostic(
                    "check",
                    "alias value argument position is out of range",
                    None,
                    FaultThread::Stage,
                ));
                return None;
            };
            *slot = Some(expression);
        } else {
            let positional = arguments.iter().any(|arg| matches!(arg, Arg::Expr(_)));
            let named = arguments.iter().any(|arg| matches!(arg, Arg::Named(_)));
            if positional && named {
                self.diagnostics.push(
                    DiagBuilder::new(DiagCode::E0450)
                        .primary(t.span)
                        .arg("first", "positional")
                        .build(),
                );
                return None;
            }
            if positional {
                self.diagnostics.push(
                    DiagBuilder::new(DiagCode::E0449)
                        .primary(t.span)
                        .arg(
                            "names",
                            alias
                                .value_params
                                .iter()
                                .map(|p| p.name.text.as_str())
                                .collect::<Vec<_>>()
                                .join(", "),
                        )
                        .build(),
                );
                return None;
            }
            let mut seen = vec![None; count];
            for argument in arguments {
                let Arg::Named(named) = argument else {
                    self.value_argument_placeholder(t.span);
                    return None;
                };
                let position = self.alias_value_position(
                    alias,
                    &named.name.text,
                    named.name.span,
                    named.name.span,
                    None,
                )?;
                let Some(first) = seen.get(position).copied() else {
                    self.diagnostics.push(internal_diagnostic(
                        "check",
                        "alias value argument position is out of range",
                        None,
                        FaultThread::Stage,
                    ));
                    return None;
                };
                if let Some(first) = first {
                    self.diagnostics.push(
                        DiagBuilder::new(DiagCode::E0452)
                            .arg("name", &named.name.text)
                            .primary(named.name.span)
                            .secondary(first, "first")
                            .build(),
                    );
                    return None;
                }
                let slot = seen.get_mut(position)?;
                *slot = Some(named.name.span);
                let expression = match &named.value {
                    ArgValue::Expr(expression) => expression,
                    ArgValue::Placeholder(_) => {
                        self.value_argument_placeholder(named.name.span);
                        return None;
                    }
                };
                let slot = by_position.get_mut(position)?;
                *slot = Some(expression);
            }
            let missing = alias
                .value_params
                .iter()
                .zip(&by_position)
                .filter_map(|(param, value)| value.is_none().then_some(param.name.text.as_str()))
                .collect::<Vec<_>>();
            if !missing.is_empty() {
                self.diagnostics.push(
                    DiagBuilder::new(DiagCode::E0453)
                        .primary(t.span)
                        .arg("names", missing.join(", "))
                        .build(),
                );
                return None;
            }
        }
        let empty = ValueContext::default();
        let use_values = values.unwrap_or(&empty);
        let names = TermContext {
            values: use_values,
            resolved: self.resolved,
            adts: &self.out.adts,
            decls: None,
            record: None,
            pattern_spans: None,
        };
        let mut terms = Vec::with_capacity(count);
        for (position, expression) in by_position.into_iter().enumerate() {
            let Some(expression) = expression else {
                self.diagnostics.push(
                    DiagBuilder::new(DiagCode::E0453)
                        .primary(t.span)
                        .arg("names", &alias.name.text)
                        .build(),
                );
                return None;
            };
            let term = match super::refine_lower::term(&self.index, &names, expression) {
                Ok(term) => term,
                Err(diagnostic) => {
                    self.diagnostics.push(*diagnostic);
                    return None;
                }
            };
            let Some(actual) = term.sort(&names) else {
                self.diagnostics.push(internal_diagnostic(
                    "check",
                    "value argument has no sort in type checking",
                    None,
                    FaultThread::Stage,
                ));
                return None;
            };
            let Some(expected) = sorts.get(position) else {
                self.diagnostics.push(internal_diagnostic(
                    "check",
                    "value parameter has no sort in type checking",
                    None,
                    FaultThread::Stage,
                ));
                return None;
            };
            if &actual != expected {
                self.diagnostics.push(
                    DiagBuilder::new(DiagCode::E0401)
                        .primary(expression.span())
                        .arg("expected", sort_label(expected))
                        .arg("found", sort_label(&actual))
                        .build(),
                );
                return None;
            }
            terms.push(term);
        }
        Some(terms)
    }

    fn alias_value_position(
        &mut self,
        alias: &AliasDecl,
        name: &str,
        span: Span,
        label_span: Span,
        suggested: Option<&str>,
    ) -> Option<usize> {
        match alias
            .value_params
            .iter()
            .position(|param| param.name.text == name)
        {
            Some(position) => Some(position),
            None => {
                let mut diagnostic = DiagBuilder::new(DiagCode::E0451)
                    .arg("name", name)
                    .arg(
                        "names",
                        alias
                            .value_params
                            .iter()
                            .map(|param| param.name.text.as_str())
                            .collect::<Vec<_>>()
                            .join(", "),
                    )
                    .primary(span);
                if let Some(suggested) = suggested {
                    diagnostic = diagnostic.arg("suggested", suggested).help_edits(
                        "rename",
                        vec![Edit {
                            span: label_span,
                            replacement: suggested.to_string(),
                        }],
                    );
                }
                self.diagnostics.push(diagnostic.build());
                None
            }
        }
    }

    fn value_argument_placeholder(&mut self, _span: Span) {
        self.diagnostics.push(internal_diagnostic(
            "check",
            "value argument placeholder reached type checking",
            None,
            FaultThread::Stage,
        ));
    }

    /// 範囲変数の種類が位置と合わないことを、範囲パラメータの名前と宣言の位置を
    /// 添えて報告する。範囲の種類ごとに直す宣言を示す（設計書 02-04「Resolving scope arguments」）。
    fn range_variable_kind_error(
        &mut self,
        name: &str,
        expected: crate::types::scope::Kind,
        actual: crate::types::scope::Kind,
        param: &str,
        declaration: Span,
        span: Span,
    ) {
        self.diagnostics.push(
            DiagBuilder::new(DiagCode::E0520)
                .primary(span)
                .arg("name", name)
                .arg("expectedScopeKind", kind_label(expected))
                .arg("found", kind_label(actual))
                .arg("param", param)
                .secondary(declaration, "kind_declared")
                .help("kind")
                .build_variant("kind_message"),
        );
    }

    fn range_kind_error(
        &mut self,
        alias: &str,
        expected: crate::types::scope::Kind,
        found: &str,
        span: Span,
    ) {
        self.diagnostics.push(
            DiagBuilder::new(DiagCode::E0520)
                .primary(span)
                .arg("name", alias)
                .arg("expectedScopeKind", kind_label(expected))
                .arg("found", found)
                .note("found")
                .build(),
        );
    }

    fn named(&mut self, t: &NamedType, scope: &Scope, values: Option<&ValueContext>) -> Ty {
        let Some(id) = self.reference(t.id) else {
            return unit();
        };
        let Some(binding) = self.resolved.bindings.get(id) else {
            return unit();
        };
        let alias = matches!(binding.kind, BindingKind::Alias);
        // 範囲付きの値の型は、角括弧の引数を型引数として読まず、範囲の添字にする。
        // 名前だけの `Scope.PathIn[R]` は型引数の位置に届くので、ここで範囲変数へ写す。
        if let BindingKind::BuiltinType(builtin) = binding.kind
            && let Some(kind) = builtin.value_kind()
        {
            let (index, span) = if let Some(scope_args) = &t.scope {
                (
                    self.range_index_from_scope(scope_args, t.id),
                    scope_args.element_span(),
                )
            } else if !t.args.is_empty() {
                let [argument] = t.args.as_slice() else {
                    self.diagnostics.push(internal_diagnostic(
                        "check",
                        "scoped type has an invalid number of range arguments",
                        None,
                        FaultThread::Stage,
                    ));
                    return unit();
                };
                (self.range_index_from_type_arg(argument), argument.span())
            } else {
                (Some(crate::types::builtin::RangeIndex::TOP), t.span)
            };
            let Some(index) = index else {
                self.diagnostics.push(internal_diagnostic(
                    "check",
                    "scoped type has no range index",
                    None,
                    FaultThread::Stage,
                ));
                return unit();
            };
            if !self.check_range_variable_kind(&t.path, kind, index.clone(), span, scope) {
                return unit();
            }
            return Ty::Con(TyCon::Builtin(builtin), Vec::new(), index);
        }
        if matches!(binding.kind, BindingKind::Alias) {
            return self.alias_type(id, t, scope, values);
        }
        if t.value_args.is_some() {
            // 値引数を持つのは範囲・値を引数に取る別名だけである。別名以外の型に
            // 届いたら、値引数を落として受理しないよう処理系の不具合として断る。
            self.diagnostics.push(internal_diagnostic(
                "check",
                "value arguments in a type reached type checking",
                None,
                FaultThread::Stage,
            ));
            return unit();
        }
        let mut budget = TypeBudget::default();
        if !alias && let Err(limit) = budget.enter(1) {
            self.type_limit(limit, t.span);
            return unit();
        }
        let mut args = Vec::new();
        for arg in &t.args {
            let ty = self.ty_with_values(arg, scope, values);
            if self.type_limit {
                return unit();
            }
            if let Err(limit) = budget.substituted(&ty, &[], if alias { 1 } else { 2 }) {
                self.type_limit(limit, arg.span());
                return unit();
            }
            args.push(ty);
        }
        if let Some((index, kind)) = scope.params.get(id) {
            let (index, kind) = (*index, *kind);
            let n = match kind {
                ParamKind::Value => 0,
                ParamKind::Ctor { arity } => arity,
            };
            if !self.arity(
                id,
                &binding.name,
                n,
                args.len(),
                t.span,
                matches!(kind, ParamKind::Ctor { .. }),
            ) {
                return unit();
            }
            return match kind {
                ParamKind::Value => Ty::Param(index),
                ParamKind::Ctor { .. } => Ty::App(index, args),
            };
        }
        let (con, arity) = match binding.kind {
            BindingKind::ExternalType => (TyCon::External(id), 0),
            BindingKind::BuiltinType(b) => {
                (TyCon::Builtin(b), b.def().map_or(0, |d| u32::from(d.arity)))
            }
            BindingKind::Data | BindingKind::Record => (
                TyCon::Adt(id),
                self.out.adts.get(id).map_or(0, |d| {
                    u32::try_from(d.type_params.len()).unwrap_or(u32::MAX)
                }),
            ),
            BindingKind::TypeParam { index, .. } => return Ty::Param(index),
            BindingKind::Alias => {
                self.alias_spans.push(t.span);
                let Some(alias) = self.aliases.get(id).cloned() else {
                    return unit();
                };
                if !self.arity(
                    id,
                    &binding.name,
                    u32::try_from(alias.type_params.len()).unwrap_or(u32::MAX),
                    args.len(),
                    t.span,
                    false,
                ) {
                    return unit();
                }
                if !self.expanding.insert(id) {
                    return unit();
                }
                if self.alias_types.get(id).is_none() {
                    self.cache_alias(id, &alias);
                }
                self.expanding.remove(&id);
                if self.invalid.contains(&id) {
                    self.invalid_alias_uses = self.invalid_alias_uses.saturating_add(1);
                    return unit();
                }
                let Some(ty) = self.alias_types.get(id) else {
                    return unit();
                };
                // 置換で同じ引数が何度も複製される場合も、複製する前に上限を検査する。
                if let Err(limit) = TypeBudget::default().substituted(ty, &args, 1) {
                    self.type_limit(limit, t.span);
                    return unit();
                }
                return ty.subst(&args.into_iter().map(TypeArg::Ty).collect::<Vec<_>>(), &[]);
            }
            // 判定の関数は型ではない。名前解決が型の位置で受け付けないので、ここへ
            // 来たら処理系の不具合として断る。
            BindingKind::Tester { .. } => {
                self.diagnostics.push(internal_diagnostic(
                    "check",
                    "generated tester reached type checking as a type",
                    None,
                    FaultThread::Stage,
                ));
                return unit();
            }
            BindingKind::Fn
            | BindingKind::BuiltinFn(_)
            | BindingKind::ImplFn { .. }
            | BindingKind::Const
            | BindingKind::Field { .. }
            | BindingKind::Ctor { .. }
            | BindingKind::Trait
            | BindingKind::Method { .. }
            | BindingKind::Effect
            | BindingKind::BuiltinEffect(_)
            | BindingKind::Op { .. }
            | BindingKind::Module(_)
            | BindingKind::NamespaceRoot
            | BindingKind::EffectVar { .. }
            | BindingKind::Local(_)
            | BindingKind::RefinementBinder => return unit(),
            // 範囲パラメータは型ではない。範囲の位置の名前は名前解決が解くが、型検査は
            // まだ範囲の変数を型引数として扱えないので、型として読んだら処理系の
            // 不具合として断る（設計書 02-04「Resolving scope arguments」）。
            BindingKind::RangeParam { .. } => {
                self.diagnostics.push(internal_diagnostic(
                    "check",
                    "range parameter reached type checking as a type",
                    None,
                    FaultThread::Stage,
                ));
                return unit();
            }
        };
        if !self.arity(id, &binding.name, arity, args.len(), t.span, true) {
            return unit();
        }
        self.checked_record_type(
            id,
            Ty::Con(
                con,
                args,
                self.resolved.scopes.get(t.id).cloned().map_or(
                    crate::types::builtin::RangeIndex::TOP,
                    crate::types::builtin::RangeIndex::fixed_expr,
                ),
            ),
        )
    }

    fn is_checked_record(&self, binding: BindingId) -> bool {
        self.checked_records.contains(&Some(binding))
    }

    // 篩を複製する局所は、型の構文を辿る再帰の枠の外に置く。
    #[inline(never)]
    fn checked_record_type(&mut self, binding: BindingId, base: Ty) -> Ty {
        if !self.is_checked_record(binding) {
            return base;
        }
        match self.out.record_refinements.get(binding) {
            Some(predicate) if *predicate != refine::Pred::True => {
                Ty::refined(base, refine::BinderName("value".into()), predicate.clone())
            }
            _ => {
                self.diagnostics.push(internal_diagnostic(
                    "check",
                    super::text::CHECKED_RECORD_REFINEMENT_MISSING,
                    None,
                    FaultThread::Stage,
                ));
                unit()
            }
        }
    }

    // 別名・ほかの record の欄が三型を読む前に、全体の述語を確定する。
    // 三型の欄は基本型・List[T]・前の欄だけを参照し、別名には依存しない。
    #[inline(never)]
    fn prepare_checked_records(&mut self) {
        for ast in self.asts {
            for top in &ast.decls {
                if let Item::Record(record) = &top.item
                    && let Some(binding) = self.binding(record.id)
                    && self.is_checked_record(binding)
                {
                    let before = self.diagnostics.len();
                    self.check_record(binding, record);
                    if self.diagnostics.len() != before {
                        self.invalidate_adt(binding, &top.item);
                    }
                    if self.type_limit {
                        return;
                    }
                }
            }
        }
    }

    fn arity(
        &mut self,
        binding: BindingId,
        name: &str,
        expected: u32,
        found: usize,
        span: Span,
        ctor: bool,
    ) -> bool {
        if usize::try_from(expected).ok() == Some(found) {
            return true;
        }
        let code = if found == 0 && ctor {
            DiagCode::E0426
        } else {
            DiagCode::E0410
        };
        let mut d = DiagBuilder::new(code)
            .arg("name", name)
            .arg("expected", expected.to_string())
            .arg("found", found.to_string())
            .primary(span);
        if code == DiagCode::E0410
            && let Some(shadowed) = self.shadowed_prelude_type(binding, span)
        {
            d = d
                .arg("shadowed", shadowed)
                .note("shadowed")
                .help("prelude_type");
        }
        self.diagnostics.push(d.build());
        false
    }
    /// 欄の基の型に対応する構成子の列。Lean の `accessorConstructors` と同じく、
    /// 所有元の data の構成子を宣言順（tag の昇順）に並べる。宣言の順に
    /// `check_data` が走るとは限らないので、解決済みの構成子の束縛から引く。
    ///
    /// record は構成子の束縛を持たず、record の束縛そのものが tag 0 の唯一の
    /// 構成子を表す（交換の `con:<record>:0`）。Lean の `dataConstructors` は
    /// record の data にもこの構成子を返すので、ここでも同じ一つを返す。宣言した
    /// モジュールによらない。
    fn data_constructor_names(&self, data: BindingId) -> Vec<refine::ConName> {
        if self
            .resolved
            .bindings
            .get(data)
            .is_some_and(|binding| binding.kind == BindingKind::Record)
        {
            return vec![refine::ConName::declared(data)];
        }
        let mut constructors: Vec<(u32, refine::ConName)> = self
            .resolved
            .bindings
            .iter()
            .filter_map(|(id, binding)| match binding.kind {
                BindingKind::Ctor { data: owner, tag } if owner == data => {
                    Some((tag, refine::ConName::declared(id)))
                }
                BindingKind::Local(_)
                | BindingKind::RefinementBinder
                | BindingKind::Ctor { .. }
                | BindingKind::Field { .. }
                | BindingKind::Fn
                | BindingKind::BuiltinFn(_)
                | BindingKind::ImplFn { .. }
                | BindingKind::Const
                | BindingKind::Data
                | BindingKind::BuiltinType(_)
                | BindingKind::Alias
                | BindingKind::Record
                | BindingKind::ExternalType
                | BindingKind::Tester { .. }
                | BindingKind::Trait
                | BindingKind::Method { .. }
                | BindingKind::Effect
                | BindingKind::BuiltinEffect(_)
                | BindingKind::Op { .. }
                | BindingKind::Module(_)
                | BindingKind::NamespaceRoot
                | BindingKind::TypeParam { .. }
                | BindingKind::EffectVar { .. }
                | BindingKind::RangeParam { .. } => None,
            })
            .collect();
        constructors.sort_by_key(|(tag, _)| *tag);
        constructors
            .into_iter()
            .map(|(_, constructor)| constructor)
            .collect()
    }

    /// 取り出しの結果に付ける欄の観測の関係（Lean の `accessorRet`・`accessorPred`）。
    ///
    /// 欄の宣言の篩と record 全体の篩は足さない。値は構築の義務を通らない経路でも
    /// 作られうるので、Lean と同じく「結果が欄の観測と等しい」ことだけを付ける。
    fn accessor_predicate(
        &self,
        record: BindingId,
        position: u32,
        base: &Ty,
    ) -> Option<refine::Pred> {
        let sort = sort_of_ty(base)?;
        if matches!(sort, Sort::Target(_)) {
            return None;
        }
        let mut core = base;
        while let Ty::Refined(refined) = core {
            core = refined.base();
        }
        let constructors = if sort == Sort::Data {
            let Ty::Con(TyCon::Adt(data), _, _) = core else {
                return None;
            };
            let constructors = self.data_constructor_names(*data);
            if constructors.is_empty() {
                return None;
            }
            constructors
        } else {
            Vec::new()
        };
        let measure = match sort {
            Sort::Bytes => Some(refine::Measure::BytesLength),
            Sort::Map => Some(refine::Measure::MapSize),
            Sort::Set => Some(refine::Measure::SetSize),
            Sort::Integer
            | Sort::Character
            | Sort::Float64
            | Sort::Float32
            | Sort::Decimal
            | Sort::Boolean
            | Sort::Unit
            | Sort::String
            | Sort::List
            | Sort::Data
            | Sort::Target(_) => None,
        };
        super::refine_check::accessor_predicate(record, position, &sort, &constructors, measure)
    }

    fn tester_binding(&self, constructor: BindingId) -> Option<BindingId> {
        self.index.tester(constructor)
    }

    fn check_data(&mut self, binding: BindingId, data: &DataDecl) {
        let (scope, s) = self.parameters(
            &data.type_params,
            Scope::default(),
            scheme(vec![], unit()),
            false,
        );
        let ret = Ty::Con(
            TyCon::Adt(binding),
            (0..s.type_params.len())
                .map(|i| Ty::Param(u32::try_from(i).unwrap_or(u32::MAX)))
                .collect(),
            crate::types::builtin::RangeIndex::TOP,
        );
        let mut ctors = vec![];
        if data.variants.is_empty() {
            self.diagnostics.push(
                DiagBuilder::new(DiagCode::E0411)
                    .arg("name", &data.name.text)
                    .primary(data.name.span)
                    .help("add")
                    .build(),
            );
        }
        for (tag, v) in data.variants.iter().enumerate() {
            let Some(id) = self.binding(v.id) else {
                continue;
            };
            let mut budget = TypeBudget::default();
            if let Err(limit) = budget.enter(1) {
                self.type_limit(limit, v.span);
            }
            if !self.type_child(&mut budget, &ret, v.span) {
                return;
            }
            // 欄の型の篩は、欄自身の値だけを値の文脈に置いて読む。data の欄は
            // 前の欄の名前を持たないので、空の文脈が Lean の `ConDecl.Scoped` の
            // 「欄の型は自己だけを参照する」（`a.SourceScoped 0 nt 0 0`）に対応する。
            let mut fields = Vec::new();
            let mut declared = Vec::new();
            for t in &v.fields {
                let values = ValueContext::default();
                let ty = self.ty_with_values(t, &scope, Some(&values));
                if !self.type_child(&mut budget, &ty, t.span()) {
                    return;
                }
                // 構成子の宣言の型（`decl_types`）と照合の束縛は、従来どおり
                // 篩を除いた基の型にする。欄の篩は、構築の欄ごとの義務と、欄を
                // 値として使う形の関数型の引数にだけ使う（`S/Rules.lean` の
                // `E_ConCall` の `ValsTel`）。record と同じ表に欄の型を残す。
                fields.push(field_base(&ty).clone());
                declared.push(ty);
            }
            if declared != fields {
                self.out.record_field_types.insert(
                    id,
                    RecordFieldTypes {
                        dependent: dependent_field_positions(&declared),
                        types: declared,
                    },
                );
            }
            let mut ctor = s.clone();
            ctor.param_names = crate::base::parameter_names::positional_names(fields.len());
            ctor.params = fields.clone();
            ctor.ret = ret.clone();
            self.out.decl_types.insert(id, ctor);
            ctors.push(CtorDef {
                name: v.name.text.clone(),
                binding: id,
                tag: u32::try_from(tag).unwrap_or(u32::MAX),
                fields,
            });
            if let Some(tester) = self.tester_binding(id) {
                let mut tester_scheme = s.clone();
                tester_scheme.param_names = vec!["value".into()];
                tester_scheme.params = vec![ret.clone()];
                tester_scheme.ret = Ty::refined(
                    basic(B::BOOLEAN),
                    refine::BinderName("r".into()),
                    tester_pred(id),
                );
                tester_scheme.effects = EffectSet::empty();
                tester_scheme.wrote_io_all = false;
                self.out.decl_types.insert(tester, tester_scheme);
                self.out.testers.insert(
                    tester,
                    super::TesterInfo {
                        data: binding,
                        constructor: id,
                    },
                );
            }
        }
        if let Some(mut a) = self.out.adts.get(binding).cloned() {
            a.ctors = ctors;
            self.out.adts.adts.insert(binding, a);
        }
    }

    fn check_record(&mut self, binding: BindingId, record: &RecordDecl) {
        let (scope, mut s) = self.parameters(
            &record.type_params,
            Scope::default(),
            scheme(vec![], unit()),
            false,
        );
        let ret = Ty::Con(
            TyCon::Adt(binding),
            (0..s.type_params.len())
                .map(|i| Ty::Param(u32::try_from(i).unwrap_or(u32::MAX)))
                .collect(),
            crate::types::builtin::RangeIndex::TOP,
        );
        let mut budget = TypeBudget::default();
        if let Err(limit) = budget.enter(1) {
            self.type_limit(limit, record.span);
        }
        if !self.type_child(&mut budget, &ret, record.span) {
            return;
        }
        let mut fields = vec![];
        let mut field_types = vec![];
        let mut base_fields = vec![];
        let mut values = ValueContext::default();
        for (position, f) in record.fields.iter().enumerate() {
            let Some(id) = self.binding(f.id) else {
                continue;
            };
            let ty = self.ty_with_values(&f.ty, &scope, Some(&values));
            if !self.type_child(&mut budget, &ty, f.ty.span()) {
                return;
            }
            // 欄の篩が前の欄を読んでよいのは、record 全体の篩へ移す頂上の層だけである
            // （Lean の `cd.args.all (wfTy 0 cd.ntys 0)`）。内側の位置の篩が前の欄を
            // 読む形は、構築・更新・照合・構成子の値のどの経路でも契約を確かめられない
            // ので、宣言で利用者向けの誤りとして断る。
            if base_reads_earlier_field(&ty) {
                self.diagnostics.push(
                    DiagBuilder::new(DiagCode::E0480)
                        .primary(f.ty.span())
                        .build(),
                );
            }
            let base = field_base(&ty).clone();
            let index = u32::try_from(position).unwrap_or(u32::MAX);
            let mut access = s.clone();
            access.param_names = vec![crate::base::parameter_names::VALUE.into()];
            access.params = vec![ret.clone()];
            // 取り出しの結果は欄の観測の関係を持つ（Lean の `accessorRet`）。欄の宣言の
            // 篩は結果へ足さない（設計書 02-05「Generating refinement obligations」）。宣言の型の表と交換の書き出しには基の型を使う。
            access.ret = base.clone();
            if let Some(pred) = self.accessor_predicate(binding, index, &base) {
                // 関係は欄の束縛を鍵にして、型検査の出力へ残す。宣言の型の表
                // （`decl_types`）は基の型のままにする。読む側は record の束縛を
                // 鍵に引くので、欄の鍵は全体の篩と混ざらない。
                self.out.record_refinements.insert(id, pred);
            }
            self.out.decl_types.insert(id, access);
            fields.push(FieldInfo {
                name: f.name.text.clone(),
                binding: id,
            });
            values = values.with_binding_facts(id, base.clone(), Some(ty.clone()));
            field_types.push(ty);
            base_fields.push(base.clone());
        }
        s.param_names = fields.iter().map(|f| f.name.clone()).collect();
        s.params = base_fields.clone();
        s.ret = ret;
        self.out.decl_types.insert(binding, s);
        let refinement = record_refinement(binding, &field_types);
        self.out.record_refinements.insert(binding, refinement);
        self.out.record_field_types.insert(
            binding,
            RecordFieldTypes {
                dependent: dependent_field_positions(&field_types),
                types: field_types.clone(),
            },
        );
        if let Some(mut a) = self.out.adts.get(binding).cloned() {
            a.record = Some(fields);
            a.ctors = vec![CtorDef {
                name: record.name.text.clone(),
                binding,
                tag: 0,
                fields: base_fields,
            }];
            self.out.adts.adts.insert(binding, a);
        }
    }

    fn invalidate_adt(&mut self, binding: BindingId, item: &Item) {
        self.invalid.insert(binding);
        match item {
            Item::Data(data) => {
                for variant in &data.variants {
                    if let Some(id) = self.binding(variant.id) {
                        self.invalid.insert(id);
                        if let Some(tester) = self.tester_binding(id) {
                            self.invalid.insert(tester);
                        }
                    }
                }
            }
            Item::Record(record) => {
                for field in &record.fields {
                    if let Some(id) = self.binding(field.id) {
                        self.invalid.insert(id);
                    }
                }
            }
            Item::Fn(_)
            | Item::Const(_)
            | Item::Alias(_)
            | Item::ExternalType(_)
            | Item::Trait(_)
            | Item::Effect(_)
            | Item::Impl(_)
            | Item::Error(_) => {}
        }
    }

    /// 関数の署名。`outer_spans` は、コードの探索の検査で制約の位置を控えるときの、`s` が先に持つ型の制約
    /// （囲む実装の制約）の位置である。型クラスのメソッドは、自己の型クラスの制約を位置なしで先に置くので
    /// `None` を渡し、控えない。
    pub fn signature(
        &mut self,
        f: &FnDecl,
        scope: Scope,
        s: Scheme,
        outer_spans: Option<&[Span]>,
    ) -> Scheme {
        self.signature_with_file(f, scope, s, None, outer_spans)
    }
    fn signature_with_file(
        &mut self,
        f: &FnDecl,
        scope: Scope,
        s: Scheme,
        file: Option<&EffectiveEffects>,
        outer_spans: Option<&[Span]>,
    ) -> Scheme {
        let before_aliases = self.invalid_alias_uses;
        let (scope, mut s) = self.parameters(&f.type_params, scope, s, true);
        // 制約の位置は、囲む実装の制約の位置に続けて積む。制約の無い関数は控えない
        if self.ide
            && let Some(outer_spans) = outer_spans
            && let Some(id) = self.binding(f.id)
        {
            let spans: Vec<Span> = outer_spans
                .iter()
                .chain(&self.ide_constraint_spans)
                .copied()
                .collect();
            debug_assert_eq!(spans.len(), s.class_constraints.len());
            if !spans.is_empty() {
                self.out.ide_class_constraint_spans.insert(id, spans);
            }
        }
        // 利用者の関数・メソッド・操作の範囲パラメータを、宣言の束縛を鍵にして
        // 一つの表へ載せる。呼び出しごとの具体化はこの表の種類の列を使う。
        if !scope.ranges.is_empty()
            && let Some(binding) = self.binding(f.id)
        {
            self.out.range_signatures.insert(
                binding,
                RangeSignature {
                    kinds: scope.ranges.clone(),
                    admission: RangeAdmission::Any,
                    shape: IoShape::Untargeted,
                },
            );
        }
        let mut budget = TypeBudget::default();
        if let Err(limit) = budget.enter(1) {
            self.type_limit(limit, f.name.span);
            return s;
        }
        s.params.clear();
        s.param_names.clear();
        let mut values = ValueContext::default();
        // 個々の引数が上限以内でも、関数型として合わせると超えることがある。
        // 具体化で大きな関数型を作る前に、宣言の段で合計を制限する（02-03）。
        for p in &f.params {
            let ty =
                p.ty.as_ref()
                    .map_or_else(unit, |ty| self.ty_with_values(ty, &scope, Some(&values)));
            if !self.type_child(&mut budget, &ty, p.span) {
                return s;
            }
            s.params.push(ty.clone());
            s.param_names.push(p.name.text.clone());
            if let Some(binding) = self.binding(p.id) {
                values = values.with_binding(binding, ty);
            }
        }
        s.ret = self.ty_with_values(&f.ret, &scope, Some(&values));
        if !self.type_child(&mut budget, &s.ret, f.ret.span()) {
            return s;
        }
        let mut effective = self.declared_uses(f.uses.as_ref(), &scope, false, Some(&values));
        if let Some(file) = file {
            let individual_valid = effective.effects.failures.len() <= 1;
            effective.effects = effective.effects.union(&file.effects);
            effective.wrote_io_all |= file.wrote_io_all;
            effective.origins.extend(file.origins.iter().cloned());
            if individual_valid
                && file.effects.failures.len() <= 1
                && let Some(origin) = file.origins.iter().find(|o| !o.effects.failures.is_empty())
            {
                self.check_failure_types(
                    &effective.effects,
                    &scope,
                    origin.span,
                    f.uses.as_ref().map(|u| u.span),
                );
            }
        }
        for error in &effective.effects.failures {
            if !self.type_child(&mut budget, error, f.name.span) {
                return s;
            }
        }
        s.effects = effective.effects.clone();
        s.wrote_io_all = effective.wrote_io_all;
        // NoFail と本体の行は、ファイル追加後の契約から作る（設計書 02-05「Declaration checks」）。
        s.no_fail = s.signature_no_fail();
        if file.is_some()
            && let Some(id) = self.binding(f.id)
        {
            self.out.effective_effects.insert(id, effective);
        }
        for (i, name) in s.effect_params.iter().enumerate() {
            if !s
                .params
                .iter()
                .any(|ty| has_effect(ty, u32::try_from(i).unwrap_or(u32::MAX)))
            {
                self.diagnostics.push(
                    DiagBuilder::new(DiagCode::E0418)
                        .arg("name", name)
                        .primary(
                            f.type_params
                                .iter()
                                .find(|p| p.kind == TypeParamKind::Effect && p.name.text == *name)
                                .map_or(f.name.span, |p| p.name.span),
                        )
                        .build(),
                );
            }
        }
        self.scopes.insert(f.id, scope);
        if before_aliases != self.invalid_alias_uses
            && let Some(id) = self.binding(f.id)
        {
            self.invalid.insert(id);
        }
        s
    }
    fn type_child(&mut self, budget: &mut TypeBudget, ty: &Ty, span: Span) -> bool {
        if self.type_limit {
            return false;
        }
        if let Err(limit) = budget.substituted(ty, &[], 2) {
            self.type_limit(limit, span);
            return false;
        }
        true
    }
    fn cache_alias(&mut self, id: BindingId, alias: &AliasDecl) {
        let before = self.diagnostics.len();
        let before_aliases = self.invalid_alias_uses;
        let scope = self.scopes.get(&alias.id).cloned().unwrap_or_default();
        // 別名の本体は、値引数を番号で持つ形で一度だけ作る。値引数の型からは
        // 前の値引数だけを引けるので、宣言の順に値を足しながら変換する。
        let mut values = ValueContext::default();
        let mut sorts = Vec::new();
        let mut value_params = Vec::with_capacity(alias.value_params.len());
        for param in &alias.value_params {
            let ty = param
                .ty
                .as_ref()
                .map_or_else(unit, |ty| self.ty_with_values(ty, &scope, Some(&values)));
            let sort = match value_parameter_sort(&ty) {
                Some(sort) => sort,
                None => {
                    self.diagnostics.push(
                        DiagBuilder::new(DiagCode::E0472)
                            .arg("name", &param.name.text)
                            .primary(param.name.span)
                            .help("value_parameter")
                            .build(),
                    );
                    self.invalid.insert(id);
                    Sort::Data
                }
            };
            sorts.push(sort.clone());
            if let Some(binding) = self.binding(param.id) {
                values = values.with_binding(binding, ty.clone());
            }
            value_params.push((param.name.text.clone(), ty));
        }
        let ty = self.ty_with_values(&alias.ty, &scope, Some(&values));
        // 別名の本体が持つ範囲の変数の番号も、宣言した範囲パラメータの個数の
        // 内側に限る。使う側の展開で初めて気付くのではなく、宣言の段で断る。
        let range_count = u32::try_from(scope.ranges.len()).unwrap_or(u32::MAX);
        if !ty.indices_valid(range_count) {
            self.diagnostics.push(internal_diagnostic(
                "check",
                "invalid scope indices in an alias body",
                None,
                FaultThread::Stage,
            ));
        }
        // Ty は誤りの型を持たない。派生した別名にも印を残し、使用側の
        // 宣言や注釈を ITy::Error にする（設計書 02-05「Error reporting and continuing checking」）。
        if before != self.diagnostics.len() || before_aliases != self.invalid_alias_uses {
            self.invalid.insert(id);
        }
        if !self.type_limit {
            self.alias_value_sorts.insert(id, sorts);
            self.alias_types.insert(id, ty.clone());
            self.out.alias_declarations.insert(
                id,
                AliasDeclTypes {
                    value_params,
                    body: ty,
                },
            );
        }
    }
    /// 別名と record・data の型が互いを要する循環を、利用者向けの誤りにする。
    /// 循環のうち別名を含むものだけを断り、data と record の相互再帰は許す。
    fn check_declaration_cycles(&mut self) {
        let mut edges: BTreeMap<BindingId, BTreeSet<BindingId>> = BTreeMap::new();
        for (binding, alias) in self
            .aliases
            .iter()
            .map(|(binding, alias)| (binding, alias.clone()))
        {
            let mut refs = BTreeSet::new();
            self.type_references(&alias.ty, &mut refs);
            edges.insert(binding, refs);
        }
        for ast in self.asts.iter() {
            for top in &ast.decls {
                let Some(binding) = self.binding(top.item.id()) else {
                    continue;
                };
                let mut refs = BTreeSet::new();
                match &top.item {
                    Item::Data(data) => {
                        for variant in &data.variants {
                            for field in &variant.fields {
                                self.type_references(field, &mut refs);
                            }
                        }
                    }
                    Item::Record(record) => {
                        for field in &record.fields {
                            self.type_references(&field.ty, &mut refs);
                        }
                    }
                    Item::Alias(_)
                    | Item::Fn(_)
                    | Item::Const(_)
                    | Item::ExternalType(_)
                    | Item::Trait(_)
                    | Item::Effect(_)
                    | Item::Impl(_)
                    | Item::Error(_) => continue,
                }
                edges.insert(binding, refs);
            }
        }
        fn visit(
            node: BindingId,
            edges: &BTreeMap<BindingId, BTreeSet<BindingId>>,
            aliases: &BindingMap<AliasDecl>,
            state: &mut BTreeMap<BindingId, u8>,
            path: &mut Vec<BindingId>,
            cycles: &mut BTreeSet<BindingId>,
        ) {
            state.insert(node, 1);
            path.push(node);
            for child in edges.get(&node).cloned().unwrap_or_default() {
                match state.get(&child).copied().unwrap_or(0) {
                    0 => visit(child, edges, aliases, state, path, cycles),
                    1 => {
                        if let Some(position) = path.iter().position(|value| *value == child) {
                            for binding in path.get(position..).unwrap_or(&[]) {
                                if aliases.get(*binding).is_some() {
                                    cycles.insert(*binding);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            path.pop();
            state.insert(node, 2);
        }
        let mut state = BTreeMap::new();
        let mut path = Vec::new();
        let mut cycles = BTreeSet::new();
        for start in edges.keys().copied().collect::<Vec<_>>() {
            if state.get(&start).copied().unwrap_or(0) == 0 {
                visit(
                    start,
                    &edges,
                    &self.aliases,
                    &mut state,
                    &mut path,
                    &mut cycles,
                );
            }
        }
        for alias in cycles {
            let Some(declaration) = self.aliases.get(alias) else {
                continue;
            };
            let name = declaration.name.text.clone();
            let span = declaration.span;
            self.diagnostics.push(
                DiagBuilder::new(DiagCode::E0431)
                    .arg("name", &name)
                    .primary(span)
                    .build(),
            );
        }
    }

    fn type_references(&self, ty: &TypeExpr, refs: &mut BTreeSet<BindingId>) {
        let mut pending = vec![ty];
        while let Some(ty) = pending.pop() {
            match ty {
                TypeExpr::Named(named) => {
                    if let Some(binding) = self.reference(named.id)
                        && matches!(
                            self.resolved.bindings.get(binding).map(|info| info.kind),
                            Some(BindingKind::Alias | BindingKind::Data | BindingKind::Record)
                        )
                    {
                        refs.insert(binding);
                    }
                    pending.extend(&named.args);
                }
                TypeExpr::Fn(function) => {
                    pending.extend(&function.params);
                    pending.push(&function.ret);
                    if let Some(uses) = &function.uses {
                        for effect in &uses.effects {
                            pending.extend(effect.args.iter().flatten());
                        }
                    }
                }
                TypeExpr::Paren(paren) => pending.push(&paren.inner),
                TypeExpr::Refined(refined) => {
                    pending.push(&refined.base);
                    self.predicate_references(&refined.pred, refs);
                }
                TypeExpr::Error(_) => {}
            }
        }
    }

    /// 篩の述語が読む record を依存に加える。述語に書ける式は
    /// 変数・リテラル・呼び出し・二項・単項・括弧だけである。
    fn predicate_references(&self, expr: &Expr, refs: &mut BTreeSet<BindingId>) {
        let mut pending = vec![expr];
        while let Some(expr) = pending.pop() {
            match expr {
                Expr::Name(name) => {
                    if let Some(binding) = self.reference(name.id)
                        && let Some(BindingKind::Field { record, .. }) =
                            self.resolved.bindings.get(binding).map(|info| info.kind)
                    {
                        refs.insert(record);
                    }
                }
                Expr::Call(call) => {
                    if let Expr::Name(name) = call.callee.as_ref() {
                        if let Some(binding) = self.reference(name.id)
                            && let Some(info) = self.resolved.bindings.get(binding)
                        {
                            match info.kind {
                                BindingKind::Field { record, .. } => {
                                    refs.insert(record);
                                }
                                BindingKind::Tester { constructor } => {
                                    if let Some(BindingKind::Ctor { data, .. }) = self
                                        .resolved
                                        .bindings
                                        .get(constructor)
                                        .map(|info| info.kind)
                                    {
                                        refs.insert(data);
                                    }
                                }
                                BindingKind::Fn
                                | BindingKind::BuiltinFn(_)
                                | BindingKind::ImplFn { .. }
                                | BindingKind::Const
                                | BindingKind::Data
                                | BindingKind::BuiltinType(_)
                                | BindingKind::Alias
                                | BindingKind::ExternalType
                                | BindingKind::Record
                                | BindingKind::Ctor { .. }
                                | BindingKind::Trait
                                | BindingKind::Method { .. }
                                | BindingKind::Effect
                                | BindingKind::BuiltinEffect(_)
                                | BindingKind::Op { .. }
                                | BindingKind::Module(_)
                                | BindingKind::NamespaceRoot
                                | BindingKind::TypeParam { .. }
                                | BindingKind::EffectVar { .. }
                                | BindingKind::RangeParam { .. }
                                | BindingKind::Local(_)
                                | BindingKind::RefinementBinder => {}
                            }
                        }
                    } else {
                        pending.push(&call.callee);
                    }
                    for arg in &call.args {
                        if let Some(value) = arg.expr() {
                            pending.push(value);
                        }
                    }
                }
                Expr::Binary(binary) => {
                    pending.push(&binary.lhs);
                    pending.push(&binary.rhs);
                }
                Expr::Unary(unary) => pending.push(&unary.operand),
                Expr::Paren(paren) => pending.push(&paren.inner),
                Expr::Lit(_) | Expr::Unit(_) | Expr::Error(_) => {}
                Expr::Interp(_)
                | Expr::List(_)
                | Expr::Record(_)
                | Expr::Pipe(_)
                | Expr::If(_)
                | Expr::Match(_)
                | Expr::Lambda(_)
                | Expr::Return(_)
                | Expr::Try(_)
                | Expr::Block(_)
                | Expr::Lazy(_)
                | Expr::With(_)
                | Expr::Handle(_)
                | Expr::Resume(_) => {}
            }
        }
    }

    /// record の射影を別名の変換から引けるよう、欄の並びと欄の型の sort の
    /// 手掛かりを先に置く。型そのものは変換せず、別名の循環を再帰で辿らない。
    fn projection_ctors(&mut self, binding: BindingId, record: &RecordDecl) -> Vec<CtorDef> {
        let mut seen = BTreeSet::new();
        let fields = record
            .fields
            .iter()
            .map(|field| {
                self.projection_hint(&field.ty, &mut seen)
                    .unwrap_or(Ty::Param(u32::MAX))
            })
            .collect();
        vec![CtorDef {
            name: record.name.text.clone(),
            binding,
            tag: 0,
            fields,
        }]
    }

    pub(super) fn projection_hint(
        &mut self,
        ty: &TypeExpr,
        seen: &mut BTreeSet<BindingId>,
    ) -> Option<Ty> {
        match ty {
            TypeExpr::Paren(paren) => self.projection_hint(&paren.inner, seen),
            TypeExpr::Refined(refined) => self.projection_hint(&refined.base, seen),
            TypeExpr::Error(_) => None,
            TypeExpr::Fn(_) => None,
            TypeExpr::Named(named) => {
                let binding = self.reference(named.id)?;
                let kind = self.resolved.bindings.get(binding)?.kind;
                match kind {
                    BindingKind::BuiltinType(id) => {
                        let args = named
                            .args
                            .iter()
                            .map(|arg| {
                                self.projection_hint(arg, seen)
                                    .unwrap_or(Ty::Param(u32::MAX))
                            })
                            .collect();
                        Some(Ty::Con(
                            TyCon::Builtin(id),
                            args,
                            crate::types::builtin::RangeIndex::TOP,
                        ))
                    }
                    BindingKind::Data | BindingKind::Record => {
                        let args = named
                            .args
                            .iter()
                            .map(|arg| {
                                self.projection_hint(arg, seen)
                                    .unwrap_or(Ty::Param(u32::MAX))
                            })
                            .collect();
                        Some(Ty::Con(
                            TyCon::Adt(binding),
                            args,
                            crate::types::builtin::RangeIndex::TOP,
                        ))
                    }
                    BindingKind::Alias => {
                        if !seen.insert(binding) {
                            let name = self
                                .aliases
                                .get(binding)
                                .map_or_else(String::new, |alias| alias.name.text.clone());
                            self.diagnostics.push(
                                DiagBuilder::new(DiagCode::E0431)
                                    .arg("name", &name)
                                    .primary(named.span)
                                    .build(),
                            );
                            return None;
                        }
                        let alias = self.aliases.get(binding).cloned();
                        let result = alias.and_then(|alias| {
                            let body = self.projection_hint(&alias.ty, seen)?;
                            let args: Vec<TypeArg> = named
                                .args
                                .iter()
                                .map(|arg| {
                                    TypeArg::Ty(
                                        self.projection_hint(arg, seen)
                                            .unwrap_or(Ty::Param(u32::MAX)),
                                    )
                                })
                                .collect();
                            Some(body.subst(&args, &[]))
                        });
                        seen.remove(&binding);
                        result
                    }
                    BindingKind::TypeParam { index, .. } => Some(Ty::Param(index)),
                    BindingKind::Fn
                    | BindingKind::BuiltinFn(_)
                    | BindingKind::ImplFn { .. }
                    | BindingKind::Const
                    | BindingKind::ExternalType
                    | BindingKind::Field { .. }
                    | BindingKind::Ctor { .. }
                    | BindingKind::Tester { .. }
                    | BindingKind::Trait
                    | BindingKind::Method { .. }
                    | BindingKind::Effect
                    | BindingKind::BuiltinEffect(_)
                    | BindingKind::Op { .. }
                    | BindingKind::Module(_)
                    | BindingKind::NamespaceRoot
                    | BindingKind::EffectVar { .. }
                    | BindingKind::RangeParam { .. }
                    | BindingKind::Local(_)
                    | BindingKind::RefinementBinder => None,
                }
            }
        }
    }

    fn prepare_aliases(&mut self) {
        // 宣言の順に依存しない。前方の別名を参照する長い連鎖でも、Rust の
        // スタックを深くせず、依存先から上限以内の型を保存する（02-03）。
        let ids: Vec<_> = self.aliases.iter().map(|(id, _)| id).collect();
        for id in ids {
            let mut pending = vec![(id, false)];
            while let Some((id, ready)) = pending.pop() {
                if self.alias_types.get(id).is_some() {
                    continue;
                }
                let Some(alias) = self.aliases.get(id) else {
                    continue;
                };
                if ready {
                    let alias = alias.clone();
                    self.cache_alias(id, &alias);
                    self.expanding.remove(&id);
                    if self.type_limit {
                        return;
                    }
                    continue;
                }
                // 循環は名前解決が拒否するが、その前提が壊れてもここで再帰しない。
                if !self.expanding.insert(id) {
                    continue;
                }
                pending.push((id, true));
                let mut types = vec![&alias.ty];
                let mut dependencies = BTreeSet::new();
                while let Some(ty) = types.pop() {
                    match ty {
                        TypeExpr::Named(t) => {
                            if let Some(target) = self.reference(t.id)
                                && self.aliases.get(target).is_some()
                            {
                                dependencies.insert(target);
                            }
                            types.extend(&t.args);
                        }
                        TypeExpr::Fn(f) => {
                            types.extend(&f.params);
                            types.push(&f.ret);
                            if let Some(uses) = &f.uses {
                                types.extend(
                                    uses.effects.iter().flat_map(|e| e.args.iter().flatten()),
                                );
                            }
                        }
                        TypeExpr::Paren(t) => types.push(&t.inner),
                        TypeExpr::Refined(t) => {
                            // 篩型は型検査が断る（`ty_inner`）。依存の順を決めるこの
                            // 走査では、依存を含みうる基だけを辿る。
                            types.push(&t.base);
                        }
                        TypeExpr::Error(_) => {}
                    }
                }
                pending.extend(dependencies.into_iter().map(|id| (id, false)));
            }
        }
    }
}

fn has_effect(ty: &Ty, index: u32) -> bool {
    match ty {
        Ty::Fn(f) => {
            f.effects.failures.iter().any(|t| has_effect(t, index))
                || f.effects.vars.contains(&EffVar(index))
                || f.params.iter().any(|t| has_effect(t, index))
                || has_effect(&f.ret, index)
        }
        Ty::Con(_, a, _) | Ty::App(_, a) => a.iter().any(|t| has_effect(t, index)),
        // 篩は行を持たない。
        Ty::Refined(r) => has_effect(r.base(), index),
        Ty::Param(_) | Ty::Rigid { .. } => false,
    }
}
fn has_param(ty: &Ty, index: u32) -> bool {
    match ty {
        Ty::Param(i) => *i == index,
        Ty::App(i, a) => *i == index || a.iter().any(|t| has_param(t, index)),
        Ty::Con(_, a, _) => a.iter().any(|t| has_param(t, index)),
        Ty::Fn(f) => {
            f.effects.failures.iter().any(|t| has_param(t, index))
                || f.params.iter().any(|t| has_param(t, index))
                || has_param(&f.ret, index)
        }
        // 型パラメータは基の型にだけ現れる。
        Ty::Refined(r) => has_param(r.base(), index),
        Ty::Rigid { .. } => false,
    }
}

pub(super) struct BodyCheckOptions<'a> {
    pub(super) bodies: super::StdlibBodies,
    pub(super) limits: Option<&'a crate::pipeline::ProofLimits>,
    pub(super) record_attempts: bool,
    pub(super) ide: bool,
    pub(super) timer: Option<&'a crate::pipeline::check_profile::CheckTimer<'a>>,
    pub(super) candidate_bindings: Vec<BindingId>,
    pub(super) candidate_probe: bool,
    pub(super) fixed_join_guides: crate::base::NodeMap<crate::types::Ty>,
    pub(super) fixed_inference: super::inference::FixedInference,
    pub(super) inference_guidance: super::inference::InferenceGuidance,
    pub(super) inference_relation_definitions: std::collections::HashSet<BindingId>,
    #[cfg(feature = "formal-exchange")]
    pub(super) observations: Option<&'a mut Vec<serde_json::Value>>,
}

/// 検査の寿命内だけ記録先を借用し、既存の型検査の出力と診断の組を保つ。
pub(super) fn check_recorded(
    modules: &ModuleTable,
    asts: &[Module],
    sources: &SourceTable,
    resolved: &ResolveOutput,
    require_main: bool,
    options: BodyCheckOptions<'_>,
) -> (TypeckOutput, Vec<Diagnostic>) {
    let BodyCheckOptions {
        bodies,
        limits,
        record_attempts,
        ide,
        timer,
        candidate_bindings,
        candidate_probe,
        fixed_join_guides,
        fixed_inference,
        inference_guidance,
        inference_relation_definitions,
        #[cfg(feature = "formal-exchange")]
        observations,
    } = options;
    // 段の境で時計を読む。検査を繰り返す回（候補の述語の回）の時間は、同じ段の名前に足す
    // （設計書 02-05「Check profiling」）。
    use crate::pipeline::check_profile::{CheckStage, CheckTimer};
    let started = timer.map(CheckTimer::now);
    let mut d = declaration_context(modules, asts, sources, resolved, require_main, ide);
    d.timer = timer;
    if d.type_limit
        || d.diagnostics
            .iter()
            .any(|diag| diag.kind == crate::diag::ReportKind::Internal)
    {
        if let (Some(timer), Some(started)) = (timer, started) {
            timer.stage(CheckStage::TypecheckDeclarations, started);
        }
        return finish_output(d);
    }
    d.proof_limits = limits;
    d.out.used_proof_limit_table = limits.is_some();
    d.record_attempts = record_attempts;
    d.candidate_bindings = candidate_bindings.into_iter().collect();
    d.candidate_probe = candidate_probe;
    d.fixed_inference = std::sync::Arc::new(fixed_inference);
    d.inference_guidance = std::sync::Arc::new(inference_guidance);
    d.inference_relation_definitions = inference_relation_definitions;
    let fixed_output = fixed_join_guides.clone();
    d.fixed_join_guides = std::sync::Arc::new(
        fixed_join_guides
            .iter()
            .map(|(node, ty)| (node, super::context::lift(ty)))
            .collect(),
    );
    // 宣言中の補助検査には可変の集合を使い、本体へ入る直前にだけ固定する
    // （設計書 02-05「Resolving type class constraints」）。
    d.impl_index = Some(super::traits::shared_table(&d));
    d.scope_inputs =
        super::scope::Inputs::collect(asts, modules, resolved, &d.out.decl_types, &d.out.impls);
    d.out.scope_inputs = std::mem::take(&mut d.scope_inputs).finish();
    super::consts::check(&mut d);
    let started = match (timer, started) {
        (Some(timer), Some(started)) => {
            timer.stage(CheckStage::TypecheckDeclarations, started);
            Some(timer.now())
        }
        _ => None,
    };
    for (node, ty) in fixed_output.iter() {
        d.out.join_guides.insert(node, ty.clone());
    }
    d.out.skipped_bodies = super::reachable::check_bodies(&mut d, modules, asts, resolved, bodies);
    d.out
        .scope_inputs
        .finish_interpolations(d.scope_inputs.interpolation_map());
    let started = match (timer, started) {
        (Some(timer), Some(started)) => {
            timer.stage(CheckStage::TypecheckBodies, started);
            Some(timer.now())
        }
        _ => None,
    };
    if d.candidate_probe {
        return finish_output(d);
    }
    super::scoped_calls::accept_program(&mut d);
    let started = match (timer, started) {
        (Some(timer), Some(started)) => {
            timer.stage(CheckStage::ScopeAcceptance, started);
            Some(timer.now())
        }
        _ => None,
    };
    let tables = super::interval::input::InputTables {
        resolved,
        constants: &d.out.consts,
        literals: &d.out.lit_values,
        range_bounds: &d.out.range_bounds,
        call_ranges: &d.out.call_ranges,
        schemes: &d.out.decl_types,
    };
    #[cfg(feature = "formal-exchange")]
    {
        d.out.interval = match observations {
            Some(sink) => d.interval.analyze_recorded(
                &tables,
                INTERVAL_ANALYSIS_FUEL,
                &mut d.diagnostics,
                Some(sink),
            ),
            None => d
                .interval
                .analyze(&tables, INTERVAL_ANALYSIS_FUEL, &mut d.diagnostics),
        };
    }
    #[cfg(not(feature = "formal-exchange"))]
    {
        d.out.interval = d
            .interval
            .analyze(&tables, INTERVAL_ANALYSIS_FUEL, &mut d.diagnostics);
    }
    if let (Some(timer), Some(started)) = (timer, started) {
        timer.stage(CheckStage::IntervalAnalysis, started);
    }
    if d.diagnostics.iter().any(Diagnostic::is_error) {
        d.out.main = None;
    }
    finish_output(d)
}

fn finish_output(mut d: Decls<'_>) -> (TypeckOutput, Vec<Diagnostic>) {
    d.out.predicate_pattern_constants =
        std::mem::take(&mut *d.predicate_pattern_constants.borrow_mut());
    (d.out, d.diagnostics)
}

fn declaration_context<'a>(
    modules: &'a ModuleTable,
    asts: &'a [Module],
    sources: &'a SourceTable,
    resolved: &'a ResolveOutput,
    require_main: bool,
    ide: bool,
) -> Decls<'a> {
    let mut d = Decls::new(modules, asts, sources, resolved);
    // コードの探索の検査では、宣言の段で型クラスの制約の位置の表も作る
    d.ide = ide;
    failure_declarations(&mut d);
    check_declarations(&mut d, require_main);
    d
}

// 型の構造と制約の検査を共用し、定数・関数本体の検査には入らない
// （設計書 02-01「Declaration-only collection」）。
pub(crate) fn declarations(
    modules: &ModuleTable,
    asts: &[Module],
    sources: &SourceTable,
    resolved: &ResolveOutput,
) -> (TypeckOutput, Vec<Diagnostic>) {
    let mut d = declaration_context(modules, asts, sources, resolved, false, false);
    d.out.alias_types = std::mem::take(&mut d.alias_types);
    finish_output(d)
}

fn register_proof_steps(d: &mut Decls<'_>, binding: Option<BindingId>, attrs: &[Attribute]) {
    let Some(attribute) = attrs.iter().find(|attr| attr.name.text == "proofSteps") else {
        return;
    };
    // 型付けの契約とは別に、本体ごとの判定に使う値と整数の位置を保存する
    // （設計書 02-05「Decision limits and steps accounting」）。
    let steps = attribute.integer.as_ref().and_then(|steps| {
        steps
            .digits
            .replace('_', "")
            .parse::<u64>()
            .ok()
            .map(|value| ProofSteps {
                value,
                span: steps.span,
            })
    });
    let (Some(binding), Some(steps)) = (binding, steps) else {
        d.diagnostics.push(internal_diagnostic(
            "check",
            "proof steps attribute has no resolved declaration or valid integer",
            None,
            FaultThread::Stage,
        ));
        return;
    };
    d.out.proof_steps.insert(binding, steps);
}

// 宣言の検査の一時的な値を、本体の再帰走査中のスタックに残さない
// （設計書 02-03「Nesting depth」）。インライン展開で枠を再び合わせない。
#[inline(never)]
fn check_declarations(d: &mut Decls<'_>, require_main: bool) {
    // record の欄の篩が別名を、別名の本文が record の射影を参照できるよう、
    // 別名の宣言を先に集める。宣言の順に依存させない。
    for ast in d.asts.iter() {
        for top in &ast.decls {
            if let Item::Alias(alias) = &top.item
                && let Some(binding) = d.binding(alias.id)
            {
                d.aliases.insert(binding, alias.clone());
            }
        }
    }
    // 相互再帰する宣言を型引数の個数で引けるよう、頭部をすべて先に置く（設計書 02-05「Declaration checks」）。
    for (module, ast) in d.asts.iter().enumerate() {
        for top in &ast.decls {
            let id = top.item.id();
            let Some(binding) = d.binding(id) else {
                continue;
            };
            if top
                .attrs
                .iter()
                .any(|attr| attr.integer.is_some() && attr.name.text != "proofSteps")
            {
                // 証明の手数以外の整数を取る属性は型検査がまだ扱わない。属性の値を
                // 落として型付けする前に、この宣言を処理系の不具合として報告する。
                d.diagnostics.push(internal_diagnostic(
                    "check",
                    "integer attribute reached type checking",
                    None,
                    FaultThread::Stage,
                ));
            }
            let (name, params, record) = match &top.item {
                Item::Alias(a) => {
                    d.aliases.insert(binding, a.clone());
                    continue;
                }
                Item::Data(a) => (&a.name, &a.type_params, false),
                Item::Record(a) => (&a.name, &a.type_params, true),
                Item::Fn(_)
                | Item::Const(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Impl(_)
                | Item::ExternalType(_)
                | Item::Error(_) => continue,
            };
            let extensible = top.attrs.iter().any(|attr| attr.name.text == "extensible");
            if extensible
                && ["Benitoite.Result.Result", "Benitoite.Option.Option"]
                    .iter()
                    .any(|name| d.resolved.stdlib(name) == Some(binding))
            {
                d.diagnostics.push(internal_diagnostic(
                    "check",
                    &format!(
                        "the standard `{}` type must not be `@extensible`",
                        name.text
                    ),
                    None,
                    FaultThread::Stage,
                ));
                return;
            }
            // 別名と record の欄の型は互いを参照できる。欄の型と篩を変換する
            // 前に、射影を解決するための欄の並び・型パラメータ・欄の sort の
            // 手掛かりだけを置く。本物の欄の型は check_record・check_data が上書きする。
            let ctors = match &top.item {
                Item::Record(record) => d.projection_ctors(binding, record),
                Item::Data(data) => d.projection_data_ctors(data),
                Item::Alias(_)
                | Item::Fn(_)
                | Item::Const(_)
                | Item::ExternalType(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Impl(_)
                | Item::Error(_) => vec![],
            };
            d.out.adts.adts.insert(
                binding,
                AdtDef {
                    extensible,
                    binding,
                    name: name.text.clone(),
                    module: ModuleId(u32::try_from(module).unwrap_or(u32::MAX)),
                    type_params: params.iter().map(|p| p.name.text.clone()).collect(),
                    ctors,
                    record: record.then(Vec::new),
                    eq_summary: TypeSummary::default(),
                    key_summary: TypeSummary::default(),
                },
            );
        }
    }
    // 別名を何度使っても宣言の制約を二度検査しない。全頭部の収集後に一度だけ移す（フック T2）。
    for ast in d.asts {
        for top in &ast.decls {
            if let Item::Alias(a) = &top.item {
                let (scope, _) = d.parameters(
                    &a.type_params,
                    Scope::default(),
                    scheme(vec![], unit()),
                    false,
                );
                d.scopes.insert(a.id, scope);
            }
        }
    }
    d.check_declaration_cycles();
    if d.type_limit {
        return;
    }
    d.prepare_checked_records();
    if d.type_limit {
        return;
    }
    d.prepare_aliases();
    if d.type_limit {
        return;
    }
    // 関数の署名の述語が record の欄を読めるよう、data・record の欄の表を
    // 関数の署名より先に埋める。宣言の順に依存させない。
    for ast in d.asts {
        for top in &ast.decls {
            let Some(binding) = d.binding(top.item.id()) else {
                continue;
            };
            let before = d.diagnostics.len();
            match &top.item {
                Item::Data(data) => d.check_data(binding, data),
                Item::Record(record) => {
                    if !d.is_checked_record(binding) {
                        d.check_record(binding, record);
                    }
                }
                Item::Fn(_)
                | Item::Const(_)
                | Item::Alias(_)
                | Item::ExternalType(_)
                | Item::Trait(_)
                | Item::Effect(_)
                | Item::Impl(_)
                | Item::Error(_) => continue,
            }
            if d.diagnostics.len() != before {
                d.invalidate_adt(binding, &top.item);
            }
            if d.type_limit {
                return;
            }
        }
    }
    for ast in d.asts {
        // 具体型もファイルの空の型パラメータ環境で一度だけ検査する。
        // 各リストの重複はここで検査し、リスト間では集合として合併する（設計書 02-05「Declaration checks」）。
        let before_file = d.diagnostics.len();
        let before_file_aliases = d.invalid_alias_uses;
        let file = d.declared_uses(ast.file_uses.as_ref(), &Scope::default(), true, None);
        let invalid_file =
            d.diagnostics.len() != before_file || d.invalid_alias_uses != before_file_aliases;
        for top in &ast.decls {
            // 実装全体に束縛はなく、同名のメソッドでも本体ごとに別の束縛を持つ
            // （設計書 02-05「Declaration checks」）。
            if let Item::Impl(implementation) = &top.item {
                for method in &implementation.fns {
                    let binding = d.binding(method.decl.id);
                    register_proof_steps(d, binding, &method.attrs);
                }
                continue;
            }
            let Some(binding) = d.binding(top.item.id()) else {
                continue;
            };
            let before = d.diagnostics.len();
            let before_aliases = d.invalid_alias_uses;
            match &top.item {
                Item::Fn(f) => {
                    let s = d.signature_with_file(
                        f,
                        Scope::default(),
                        scheme(vec![], unit()),
                        Some(&file),
                        Some(&[]),
                    );
                    let s = precise_builtin_signature(d, binding, s);
                    d.out.decl_types.insert(binding, s);
                    if invalid_file {
                        d.invalid.insert(binding);
                    }
                    register_proof_steps(d, Some(binding), &top.attrs);
                }
                Item::Const(c) => {
                    // 定数の宣言の型は、局所を全て隠した文脈で読む（S/Rules.lean の
                    // E_Const。S/CheckInfer.lean の定数の腕は、宣言の型と本体を
                    // `Γ.map fun _ => none` の空の文脈で扱う）。値の文脈を持たない
                    // 変換は篩型を処理系の不具合として断るので、空の文脈を渡す。
                    let values = ValueContext::default();
                    let ty = d.ty_with_values(&c.ty, &Scope::default(), Some(&values));
                    d.out.decl_types.insert(binding, scheme(vec![], ty));
                }
                Item::Data(_) | Item::Record(_) => {}
                Item::Alias(a) => {
                    let ty = if let Some(ty) = d.alias_types.get(binding) {
                        ty.clone()
                    } else {
                        d.cache_alias(binding, a);
                        d.alias_types.get(binding).cloned().unwrap_or_else(unit)
                    };
                    if d.type_limit {
                        return;
                    }
                    let mut type_index = 0_u32;
                    for p in &a.type_params {
                        if d.invalid.contains(&binding) {
                            break;
                        }
                        // 範囲パラメータは型パラメータの番号を持たない。本体の
                        // 範囲の位置で使うかを、型引数の使用として数えない。
                        if matches!(p.kind, TypeParamKind::Range(_)) {
                            continue;
                        }
                        if !has_param(&ty, type_index) {
                            d.diagnostics.push(
                                DiagBuilder::new(DiagCode::E0432)
                                    .arg("param", &p.name.text)
                                    .arg("name", &a.name.text)
                                    .primary(a.name.span)
                                    .build(),
                            );
                        }
                        type_index = type_index.saturating_add(1);
                    }
                }
                Item::Effect(e) => {
                    let name = d.effect_name(binding).unwrap_or(EffectName::User(
                        binding,
                        crate::types::builtin::RangeIndex::TOP,
                    ));
                    let mut ops = vec![];
                    for op in &e.ops {
                        if let Some(id) = d.binding(op.id) {
                            let f = FnDecl {
                                id: op.id,
                                span: op.span,
                                name: op.name.clone(),
                                type_params: op.type_params.clone(),
                                params: op.params.clone(),
                                ret: op.ret.clone(),
                                uses: None,
                                body: None,
                            };
                            let mut s = d.signature(
                                &f,
                                Scope::default(),
                                scheme(vec![], unit()),
                                Some(&[]),
                            );
                            s.effects.insert_name(name.clone());
                            d.out.decl_types.insert(id, s);
                            ops.push(id);
                        }
                    }
                    d.out.effects.insert(
                        binding,
                        EffectDef {
                            binding,
                            name,
                            display_name: e.name.text.clone(),
                            ops,
                            issuers: vec![],
                        },
                    );
                }
                Item::Trait(_) | Item::Impl(_) | Item::ExternalType(_) | Item::Error(_) => {}
            }
            if d.type_limit {
                return;
            }
            if d.diagnostics.len() != before || d.invalid_alias_uses != before_aliases {
                d.invalid.insert(binding);
                match &top.item {
                    Item::Data(a) => {
                        for v in &a.variants {
                            if let Some(id) = d.binding(v.id) {
                                d.invalid.insert(id);
                            }
                        }
                    }
                    Item::Record(a) => {
                        for f in &a.fields {
                            if let Some(id) = d.binding(f.id) {
                                d.invalid.insert(id);
                            }
                        }
                    }
                    Item::Effect(a) => {
                        for op in &a.ops {
                            if let Some(id) = d.binding(op.id) {
                                d.invalid.insert(id);
                            }
                        }
                    }
                    Item::Fn(_)
                    | Item::Const(_)
                    | Item::Alias(_)
                    | Item::Trait(_)
                    | Item::Impl(_)
                    | Item::ExternalType(_)
                    | Item::Error(_) => {}
                }
            }
        }
    }
    path_bases_membership(d);
    check_range_signatures(d);
    super::external::check(d);
    super::traits::collect(d);
    check_impl_targets(d);
    summaries(&mut d.out.adts);
    // 欄の型が全てそろった後で、data・record の変性を推論し、Lean の検証の条件で
    // 検査し直す（設計書 02-05「Variance inference for data and records」）。検証の失敗は推論の不具合である。
    let variance_decls = super::variance::collect_variance_decls(d);
    let variances = super::variance::infer_data_variances(&variance_decls);
    if let Err(binding) = super::variance::verify_data_variances(&variance_decls, &variances) {
        let name = d
            .out
            .adts
            .get(binding)
            .map_or("", |adt| adt.name.as_str())
            .to_string();
        d.diagnostics.push(internal_diagnostic(
            "check",
            &format!("the inferred variances of `{name}` do not satisfy the declaration"),
            None,
            FaultThread::Stage,
        ));
    }
    d.out.data_variances = variances;
    check_entry(d, require_main);
    super::traits::check_impls(d);
}

// ソースの署名の食い違いを隠さず、呼び出し側が使う表へ入れる前に照合する
// （設計書 02-05「Declaration checks」）。
#[inline(never)]
fn precise_builtin_signature(d: &mut Decls<'_>, binding: BindingId, declared: Scheme) -> Scheme {
    use crate::builtin_catalog::{
        builtin_decl,
        table::{StandardNames, WIDEN_CONVERSIONS, builtin_precise_scheme, builtin_widen_scheme},
    };
    if d.resolved.stdlib(UNSIGNED_INTEGER8_TO_INTEGER) == Some(binding) {
        return precise_wrapper_signature(d, binding, declared);
    }
    let Some(crate::resolve::Binding {
        kind: BindingKind::BuiltinFn(id),
        ..
    }) = d.resolved.bindings.get(binding)
    else {
        return declared;
    };
    let name = builtin_decl(*id).map(|decl| decl.name);
    let widen = name.is_some_and(|name| WIDEN_CONVERSIONS.iter().any(|(n, _, _)| *n == name));
    if !widen && !matches!(name, Some("List.head" | "List.tail")) {
        return declared;
    }
    let precise = if widen {
        builtin_widen_scheme(*id)
    } else {
        StandardNames::from_resolved(d.resolved)
            .and_then(|names| builtin_precise_scheme(*id, &names))
    };
    if let Some(precise) = precise {
        let mut base = precise.clone();
        base.params = base.params.iter().map(Ty::erase_refinements).collect();
        base.ret = base.ret.erase_refinements();
        if base == declared {
            return precise;
        }
    }
    d.invalid.insert(binding);
    d.diagnostics.push(internal_diagnostic(
        "check",
        "missing standard names or inconsistent precise builtin declaration",
        None,
        FaultThread::Stage,
    ));
    declared
}

/// 本体で `Byte.toInteger(b)` を呼ぶ標準の包み（Lean の `StandardAliasBodies` の
/// `UnsignedInteger8_toInteger`）。
const UNSIGNED_INTEGER8_TO_INTEGER: &str = "Benitoite.UnsignedInteger8.toInteger";

/// 幅を広げる変換を包む標準の関数に、包む組込みと同じ精密な結果の署名を与える。宣言の文面には
/// `refinement(v: Integer) where v = b` を書けない（E0401）ので、`precise_builtin_signature` と同じく、篩を外した基が
/// 宣言と一致することを確かめてから使う。本体の `return Byte.toInteger(b)` は精密な
/// `Byte.toInteger` の結果で、この結果の篩を満たす。
fn precise_wrapper_signature(d: &mut Decls<'_>, binding: BindingId, declared: Scheme) -> Scheme {
    use crate::builtin_catalog::{lookup_builtin, table::builtin_widen_scheme};
    let precise = lookup_builtin("Byte.toInteger").and_then(builtin_widen_scheme);
    if let Some(precise) = precise {
        let mut base = precise.clone();
        base.params = base.params.iter().map(Ty::erase_refinements).collect();
        base.ret = base.ret.erase_refinements();
        if base == declared {
            return precise;
        }
    }
    d.invalid.insert(binding);
    d.diagnostics.push(internal_diagnostic(
        "check",
        "inconsistent precise standard wrapper declaration",
        None,
        FaultThread::Stage,
    ));
    declared
}

/// 実装の対象に篩型を書いた宣言を E0479 で断る（設計書 02-05「Implementation checks」）。
///
/// 対象は辞書の選択の鍵になる型であり、`SatAll` が読む正規化した型と、不変の
/// 辞書の対象の下で `implement Show[Integer]` が `Show[refinement(v: Integer) where 0 < v]` の
/// 辞書として選ばれることを確かめていない。この形を断って、処理系が受理した比較対象を
/// Lean の実入口でも受理するという P1 を保つ（設計書 07-04「Scope of the formalization with refinements」）。
///
/// 対象は宣言の型の変換（別名の展開を含む）の後で読む。別名が指す篩型も同じ形で
/// 断り、メソッドを無効にして実装の表の鍵を作らせない。対象を誤った別名と同じ
/// 仮の型に置き換えるのは、表の鍵からこの実装を除くためである（02-05「Error reporting
/// and continuing checking」）。
fn check_impl_targets(d: &mut Decls<'_>) {
    let rejected: Vec<_> = d
        .asts
        .iter()
        .flat_map(|ast| &ast.decls)
        .filter_map(|top| {
            let Item::Impl(implementation) = &top.item else {
                return None;
            };
            let definition = d.out.impls.get(implementation.id)?;
            let TypeArg::Ty(target) = &definition.target else {
                return None;
            };
            ty_contains_refinement(target)
                .then_some((definition.decl, implementation.target.span()))
        })
        .collect();
    for (decl, span) in rejected {
        d.diagnostics.push(
            DiagBuilder::new(DiagCode::E0479)
                .primary(span)
                .help("base")
                .build(),
        );
        let Some(mut definition) = d.out.impls.get(decl).cloned() else {
            continue;
        };
        for method in &definition.methods {
            d.invalid.insert(*method);
        }
        // 表の鍵を作らない。誤った別名の対象と同じ扱いにする。
        definition.target = TypeArg::Head(TyHead::Param(u32::MAX));
        definition.target_con = TyCon::Builtin(B::UNIT);
        d.out.impls.insert(decl, definition);
    }
}

/// 型のどこかに篩の層があるか。実装の対象は別名の展開の後で読む。
fn ty_contains_refinement(ty: &Ty) -> bool {
    match ty {
        Ty::Refined(_) => true,
        Ty::App(_, args) | Ty::Con(_, args, _) => args.iter().any(ty_contains_refinement),
        Ty::Fn(f) => {
            f.params.iter().any(ty_contains_refinement)
                || ty_contains_refinement(&f.ret)
                || f.effects.failures.iter().any(ty_contains_refinement)
        }
        Ty::Param(_) | Ty::Rigid { .. } => false,
    }
}

// 分類は標準の組み込み表にだけ持たせ、解決済みの束縛へ対応を保存する
// （設計書 02-05「Representation of types and effects」）。
fn check_range_signatures(d: &mut Decls<'_>) {
    let resolved = d.resolved;
    let builtin = |binding| {
        resolved.bindings.get(binding).and_then(|b| {
            if let BindingKind::BuiltinFn(id) = b.kind {
                Some(id)
            } else {
                resolved.builtin_ops.get(binding).copied()
            }
        })
    };
    // 書き換えが必要な標準署名だけを複製し、利用者の宣言は参照のまま検査する。
    let parameterized = d
        .out
        .decl_types
        .iter()
        .filter_map(|(binding, scheme)| {
            let id = builtin(binding)?;
            let ranges = crate::builtin_catalog::table::builtin_range_signature(id)?;
            if ranges.range_count() == 0 {
                return None;
            }
            Some((
                binding,
                crate::builtin_catalog::table::parameterize_builtin_signature(id, scheme),
            ))
        })
        .collect::<Vec<_>>();
    let mut failed = BTreeSet::new();
    for (binding, scheme) in parameterized {
        if let Some(scheme) = scheme {
            d.out.decl_types.insert(binding, scheme);
        } else {
            failed.insert(binding);
        }
    }
    for (binding, scheme) in d.out.decl_types.iter() {
        if d.invalid.contains(&binding) {
            continue;
        }
        let valid = if let Some(id) = builtin(binding) {
            if let Some(ranges) = crate::builtin_catalog::table::builtin_range_signature(id) {
                d.out.range_signatures.insert(binding, ranges);
            }
            !failed.contains(&binding)
                && crate::builtin_catalog::table::builtin_signature_valid(id, scheme)
        } else {
            // 利用者の宣言は、その宣言が置いた範囲パラメータの個数で添字を検査する。
            // 表に無い宣言は範囲パラメータを宣言していないので 0 個である。
            let count = d
                .out
                .range_signatures
                .get(binding)
                .map_or(0, |signature| signature.range_count());
            let count = u32::try_from(count).unwrap_or(u32::MAX);
            scheme.fn_ty().indices_valid(count)
        };
        if !valid {
            d.invalid.insert(binding);
            d.diagnostics.push(internal_diagnostic(
                "check",
                "invalid scope indices or range metadata in a declaration signature",
                None,
                FaultThread::Stage,
            ));
        }
    }
}
fn returns_result(d: &Decls<'_>, ty: &Ty) -> bool {
    match ty {
        Ty::Con(TyCon::Adt(id), args, _)
            if Some(*id) == d.resolved.stdlib("Benitoite.Result.Result") =>
        {
            args == &vec![unit(), basic(B::STRING)]
        }
        // 型の頭は基で決まる。
        Ty::Refined(r) => returns_result(d, r.base()),
        Ty::Con(..) | Ty::Fn(_) | Ty::Param(_) | Ty::App(..) | Ty::Rigid { .. } => false,
    }
}
fn check_entry(d: &mut Decls<'_>, require_main: bool) {
    if let Some(id) = d.resolved.main {
        if let Some(s) = d.out.decl_types.get(id).cloned() {
            let mut diag = DiagBuilder::new(DiagCode::E0415);
            if let Some(span) = d.resolved.bindings.get(id).and_then(|b| b.span) {
                diag = diag.primary(span);
            }
            let mut bad = false;
            if !s.params.is_empty() {
                diag = diag.note("params");
                bad = true;
            }
            if !s.type_params.is_empty()
                || !s.effect_params.is_empty()
                || d.out
                    .range_signatures
                    .get(id)
                    .is_some_and(|signature| signature.range_count() > 0)
            {
                diag = diag.note("type_params");
                bad = true;
            }
            let result = returns_result(d, &s.ret);
            if s.ret != unit() && !result {
                diag = diag.note("ret");
                bad = true;
            }
            if bad {
                d.diagnostics.push(diag.build());
            } else {
                d.out.main = Some(MainInfo {
                    binding: id,
                    returns_result: result,
                });
            }
        }
    } else if require_main {
        d.diagnostics
            .push(DiagBuilder::new(DiagCode::E0414).help("define").build());
    }
    for ast in d.asts {
        for top in &ast.decls {
            if let Item::Fn(f) = &top.item
                && top.attrs.iter().any(|a| a.name.text == "test")
                && let Some(id) = d.binding(f.id)
                && let Some(s) = d.out.decl_types.get(id)
                && (!s.params.is_empty()
                    || !s.type_params.is_empty()
                    || !s.effect_params.is_empty()
                    || d.out
                        .range_signatures
                        .get(id)
                        .is_some_and(|signature| signature.range_count() > 0)
                    || (s.ret != unit() && !returns_result(d, &s.ret)))
            {
                d.diagnostics.push(
                    DiagBuilder::new(DiagCode::E0806)
                        .primary(f.name.span)
                        .build(),
                );
            }
        }
    }
    super::effects::check_entries(d);
}
fn summaries(adts: &mut AdtTable) {
    loop {
        let mut changed = false;
        let updates: Vec<_> = adts
            .adts
            .iter()
            .map(|(id, a)| {
                let mut eq = TypeSummary::default();
                let mut key = TypeSummary::default();
                for c in &a.ctors {
                    for t in &c.fields {
                        merge(&mut eq, summary(t, adts, false));
                        merge(&mut key, summary(t, adts, true));
                    }
                }
                (id, eq, key)
            })
            .collect();
        for (id, eq, key) in updates {
            if let Some(mut a) = adts.get(id).cloned() {
                changed |= a.eq_summary != eq || a.key_summary != key;
                a.eq_summary = eq;
                a.key_summary = key;
                adts.adts.insert(id, a);
            }
        }
        if !changed {
            break;
        }
    }
}
fn merge(a: &mut TypeSummary, b: TypeSummary) {
    a.always |= b.always;
    for i in b.depends_on {
        if let Err(p) = a.depends_on.binary_search(&i) {
            a.depends_on.insert(p, i);
        }
    }
}
fn summary(ty: &Ty, adts: &AdtTable, key: bool) -> TypeSummary {
    let mut out = TypeSummary::default();
    match ty {
        Ty::Param(i) => out.depends_on.push(*i),
        // 篩型の等値・鍵は基の型に従う。
        Ty::Refined(r) => return summary(r.base(), adts, key),
        Ty::Fn(_) | Ty::App(..) | Ty::Rigid { .. } | Ty::Con(TyCon::External(_), _, _) => {
            out.always = !key
        }
        Ty::Con(TyCon::Builtin(b), args, _) => {
            if key {
                out.always = matches!(*b, B::FLOAT | B::FLOAT32);
            } else {
                out.always = b.def().is_some_and(|d| {
                    matches!(
                        d.class,
                        BuiltinTypeClass::Opaque | BuiltinTypeClass::Resource
                    )
                });
            }
            if b.def()
                .is_some_and(|d| d.class == BuiltinTypeClass::Collection)
            {
                for a in args {
                    merge(&mut out, summary(a, adts, key));
                }
            }
        }
        Ty::Con(TyCon::Adt(id), args, _) => {
            if let Some(a) = adts.get(*id) {
                let s = if key { &a.key_summary } else { &a.eq_summary };
                out.always = s.always;
                for i in &s.depends_on {
                    if let Some(arg) = usize::try_from(*i).ok().and_then(|i| args.get(i)) {
                        merge(&mut out, summary(arg, adts, key));
                    }
                }
            }
        }
    }
    out
}

// 標準の同一性を名前解決の表から得る。利用者が同じ綴りを宣言しても一致しない
// （設計書 02-05「Representation of types and effects」）。
fn failure_declarations(d: &mut Decls<'_>) {
    let (Some(effect), Some(op)) = (
        d.resolved.stdlib("Benitoite.Failure.Fail"),
        d.resolved.stdlib("Benitoite.Failure.raise"),
    ) else {
        return;
    };
    let s = crate::types::builtin::FAILURE.scheme();
    d.out.decl_types.insert(op, s);
    d.out.effects.insert(
        effect,
        EffectDef {
            binding: effect,
            name: EffectName::User(effect, crate::types::builtin::RangeIndex::TOP),
            display_name: "Failure.Fail".into(),
            ops: vec![op],
            issuers: vec![],
        },
    );
}

// 発行も効果の所属一覧へ含め、操作を全て扱うハンドラから効果を差し引かせない。
// 束縛の種類は通常の関数のままにして、ハンドラの節としての指定は認めない
// （設計書 07-04「Trust conditions of the formalization with refinements」、Builtins.CoreAssumptions.pathBases_membership）。
fn path_bases_membership(d: &mut Decls<'_>) {
    if let (Some(effect), Some(issuer)) = (
        d.resolved.stdlib("Benitoite.IO.Process.Environment"),
        d.resolved.stdlib("Benitoite.IO.Process.pathBases"),
    ) && let Some(mut definition) = d.out.effects.get(effect).cloned()
    {
        definition.issuers.push(issuer);
        d.out.effects.insert(effect, definition);
    }
}

#[cfg(test)]
mod builtin_sort_tests {
    use super::{B, builtin_sort_class};

    /// 組み込みの型の表の全ての項目が、sort の分類に明示されていること。
    /// 分類に無い組み込みは sort を持たない扱いになり、書き忘れが診断の違いとしてしか
    /// 現れないので、表と分類の対応をここで固定する。
    #[test]
    fn every_builtin_type_has_an_explicit_sort_class() {
        let count = crate::types::builtin::BUILTIN_TYPES.len();
        let ids: Vec<u16> = (0..count)
            .filter_map(|index| u16::try_from(index).ok())
            .collect();
        assert_eq!(ids.len(), count, "builtin type numbers must fit in u16");
        let unclassified: Vec<u16> = ids
            .into_iter()
            .filter(|index| builtin_sort_class(B(*index)).is_none())
            .collect();
        assert!(
            unclassified.is_empty(),
            "unclassified builtin types: {unclassified:?}"
        );
    }
}
