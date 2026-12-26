//! 芯を解いた後、出どころと明示する型の検査先から各型変数の層を決める。
//! 芯の同値類と層の同値類を分け、合成した型へ行き先の層が逆流するのを防ぐ
//! （設計書 02-05「Determining refinement layers」）。
use super::Solver;
use crate::base::NodeId;
use crate::diag::DiagCode;
use crate::syntax::ast::{BinOp, CallExpr, UnOp};
use crate::typeck::context::{Body, IArg, JoinRecord, JoinSource};
use crate::typeck::infer::*;
use crate::typeck::refine_value::ValueCandidate;
use crate::types::refine::{
    BinderName, Comparison, LogicBuiltin, Pred, Sort, Term, TermVar, logic_app,
};
use crate::types::variance::Polarity;
use crate::types::{TyCon, builtin::BuiltinTypeId as B};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

pub(in crate::typeck) mod text {
    pub const HIDDEN_LAYER_CONFLICT: &str =
        "the types have different refinements that are omitted from this type display";
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::typeck) enum PairKind {
    Equal,
    Base,
    Flow,
}
#[derive(Debug)]
struct RetainedPair {
    kind: PairKind,
    a: ITy,
    b: ITy,
    reason: Reason,
    checked: bool,
    context: ValueCtxId,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Owner {
    Variable(u32),
}
#[derive(Clone, Debug)]
struct Layer {
    binder: BinderName,
    pred: crate::types::refine::SharedPred,
}
impl PartialEq for Layer {
    fn eq(&self, other: &Self) -> bool {
        super::refined_norm(&self.pred, &self.binder)
            == super::refined_norm(&other.pred, &other.binder)
    }
}
type Layers = Option<Layer>;
#[derive(Clone)]
enum Atom {
    Cell(usize),
    Fixed(Layers),
}
#[derive(Clone)]
struct Source {
    atom: Atom,
    checked: bool,
    context: ValueCtxId,
    reason: Reason,
}
/// 穴の列の型と、元の引数への義務の型は同じ署名から別々に射影する。
#[derive(Clone)]
pub(in crate::typeck) enum PartialProjection {
    Parameter(usize),
    Source(usize),
    Result,
    Function(Box<(IContract, IEffect)>),
}
#[derive(Clone)]
struct PartialSignature {
    telescope: crate::typeck::calls::HoleTelescope,
    projection: PartialProjection,
    span: crate::base::Span,
}
impl PartialSignature {
    /// 署名の層を読んだ後で写し、失敗は finish の専用診断で報告する。
    /// 大きな分岐は通常の射影の枠に含めない（設計書 02-05「Determining refinement layers」）。
    #[inline(never)]
    fn project(&self, function: &IFnTy, call: crate::base::NodeId) -> ITy {
        let Ok((params, ret)) = self.telescope.signature(function) else {
            return ITy::Error;
        };
        match &self.projection {
            PartialProjection::Parameter(hole) => params.get(*hole).cloned().unwrap_or(ITy::Error),
            PartialProjection::Source(hole) => params
                .get(*hole)
                .map_or(ITy::Error, |ty| self.telescope.source(call, *hole, ty)),
            PartialProjection::Result => ret,
            PartialProjection::Function(output) => {
                let (contract, effect) = output.as_ref();
                ITy::Fn(Box::new(IFnTy {
                    contract: contract.clone(),
                    params,
                    ret,
                    effect: effect.clone(),
                }))
            }
        }
    }

    /// 穴の並べ替えの後も、演算子の層の印は元の署名の同じ位置から読む。
    #[inline(never)]
    fn source_position(&self, function: &IFnTy, position: usize) -> Option<usize> {
        let offset = |index: usize| {
            function
                .params
                .iter()
                .take(index)
                .fold(1usize, |n, ty| n.saturating_add(flatten(ty).len()))
        };
        match &self.projection {
            PartialProjection::Parameter(hole) | PartialProjection::Source(hole) => self
                .telescope
                .position(*hole)
                .map(|index| offset(index).saturating_add(position)),
            PartialProjection::Result => {
                Some(offset(function.params.len()).saturating_add(position))
            }
            PartialProjection::Function(_) => {
                let mut remaining = position.checked_sub(1)?;
                for hole in 0..self.telescope.arity() {
                    let index = self.telescope.position(hole)?;
                    let count = flatten(function.params.get(index)?).len();
                    if remaining < count {
                        return Some(offset(index).saturating_add(remaining));
                    }
                    remaining = remaining.checked_sub(count)?;
                }
                Some(offset(function.params.len()).saturating_add(remaining))
            }
        }
    }
}
#[derive(Clone)]
enum LayerRule {
    Operator(Box<PendingOperator>),
    CallSignature {
        source: ITy,
        call: crate::base::NodeId,
        parameter: Option<usize>,
        arity: usize,
        partial: Option<Box<PartialSignature>>,
    },
    Join {
        record: JoinRecord,
    },
    ReturnErase {
        source: ITy,
    },
    TryError {
        source: ITy,
    },
    Destination {
        ty: ITy,
    },
}
struct Rule {
    target: ITy,
    kind: LayerRule,
}
#[derive(Default)]
struct Class {
    parent: usize,
    fixed: Vec<Layers>,
    sources: Vec<Source>,
    rules: Vec<(usize, usize)>,
    decided: Layers,
    destinations: Vec<Atom>,
    destination_checks: Vec<Atom>,
    // 不変の位置では演算子から推論した層だけを採らない（設計書 02-05「Destination-driven type arguments and element types」）。
    invariant: bool,
    // 生成する型の負・不変の位置で、新しく選ぶ型引数の層を基にする。
    default_base: bool,
    // 頂上ではなく内側の位置では、隠れた束縛（`$n`）を読む層だけを基にして、
    // 利用者が書いた篩の層は残す。選んだ層を見てから決めるので、既定化の印だけでは
    // 決めず、`decide_components` が選んだ層を読むときに外す。
    default_base_hidden: bool,
    decided_operator: bool,
    scopes: Vec<usize>,
    // handle の失敗の型の範囲を持つ類。演算子の層に限らず、範囲の外の局所を読む層を
    // 基の型に落とす（handle の外へ節の局所を参照する篩を出さない）。
    failure_scoped: bool,
    cyclic: bool,
}
pub(in crate::typeck) struct TryReturn {
    pub target: ITy,
    pub ret: ITy,
    pub result: ITy,
    pub node: crate::base::NodeId,
    pub reason: Reason,
    pub core_failed: bool,
}
/// 無い本体にはこの状態も保持の列も確保しない（設計書 02-05「Determining refinement layers」）。生成の時点に必要な
/// 固定型・演算子の材料だけを先に置き、生の組は解く段で所有権を移す。
#[derive(Default)]
pub(in crate::typeck) struct LayerState {
    pairs: Vec<RetainedPair>,
    indexed_obligations: usize,
    obligations: HashMap<crate::base::Span, Vec<usize>>,
    pub call_shapes: HashSet<crate::base::Span>,
    pub known: Vec<(ITy, ITy)>,
    pub tries: Vec<(ITy, ITy)>,
    pub try_returns: Vec<TryReturn>,
    rules: Vec<Rule>,
    immediate_pipes: HashSet<NodeId>,
    immediate_pipe_holes: HashSet<crate::base::Span>,
    lists: Vec<JoinRecord>,
    cells: BTreeMap<(Owner, usize), usize>,
    classes: Vec<Class>,
    shapes: BTreeMap<Owner, ITy>,
    pub scopes: Vec<(ITy, Option<ValueCtxId>)>,
    /// `scopes` のうち、handle の失敗の型の範囲の番号。
    pub failure_scopes: HashSet<usize>,
    /// 層の類の根ごとの、`cells` の順で最初のセル。`decide` の初めに作り、`join_sources` が
    /// 引く。`decide` の間はセルも類の結びも変わらないので、作り直さない。
    class_cells: BTreeMap<usize, (Owner, usize)>,
}
pub(in crate::typeck) fn constraint_has_layers(c: &Constraint) -> bool {
    match c {
        Constraint::Equal {
            expected, found, ..
        } => expected.has_refinement() || found.has_refinement(),
        Constraint::Flow { from, to, .. } | Constraint::Base { from, to, .. } => {
            from.has_refinement() || to.has_refinement()
        }
        Constraint::Try { target, result, .. } => {
            target.has_refinement() || result.has_refinement()
        }
        Constraint::OneOf { .. }
        | Constraint::Equality { .. }
        | Constraint::Key { .. }
        | Constraint::Class { .. }
        | Constraint::Resource { .. }
        | Constraint::EffSub { .. }
        | Constraint::Refine(_) => false,
    }
}
/// 層の述語が、その層の値の束縛より外の型の束縛（関数型の引数など）を読むか。
/// 型の中の束縛子を読む層は、閉じた型引数として採れない
/// （設計書 02-05「Destination-driven type arguments and element types」）。
fn layers_reference_outer_bound(layers: &Layers) -> bool {
    let Some(layer) = layers else {
        return false;
    };
    let mut preds = vec![&*layer.pred];
    let mut terms = Vec::new();
    while let Some(pred) = preds.pop() {
        match pred {
            crate::types::refine::Pred::True | crate::types::refine::Pred::False => {}
            crate::types::refine::Pred::Eq(left, right)
            | crate::types::refine::Pred::ObsEq(_, left, right)
            | crate::types::refine::Pred::Le(left, right)
            | crate::types::refine::Pred::Lt(left, right) => {
                terms.push(left);
                terms.push(right);
            }
            crate::types::refine::Pred::Compare { left, right, .. } => {
                terms.push(left);
                terms.push(right);
            }
            crate::types::refine::Pred::FloatClass { value, .. }
            | crate::types::refine::Pred::DecimalRepresented(value)
            | crate::types::refine::Pred::CharactersIn { text: value, .. }
            | crate::types::refine::Pred::Member { value, .. }
            | crate::types::refine::Pred::ConstructorIs { value, .. } => terms.push(value),
            crate::types::refine::Pred::And(left, right)
            | crate::types::refine::Pred::Or(left, right) => {
                preds.push(left);
                preds.push(right);
            }
            crate::types::refine::Pred::Not(argument) => preds.push(argument),
        }
    }
    while let Some(term) = terms.pop() {
        match term {
            crate::types::refine::Term::Var(crate::types::refine::TermVar::Bound(index)) => {
                if *index > 0 {
                    return true;
                }
            }
            crate::types::refine::Term::Var(
                crate::types::refine::TermVar::Local(_)
                | crate::types::refine::TermVar::ArgSlot { .. },
            )
            | crate::types::refine::Term::Integer(_)
            | crate::types::refine::Term::Character(_)
            | crate::types::refine::Term::Float64(_)
            | crate::types::refine::Term::Float32(_)
            | crate::types::refine::Term::Decimal { .. }
            | crate::types::refine::Term::Boolean(_)
            | crate::types::refine::Term::Unit
            | crate::types::refine::Term::String(_)
            | crate::types::refine::Term::BytesValue(_)
            | crate::types::refine::Term::TargetValue(_) => {}
            crate::types::refine::Term::ListValue(items)
            | crate::types::refine::Term::SetValue(items)
            | crate::types::refine::Term::App {
                arguments: items, ..
            } => {
                terms.extend(items.iter().flatten());
            }
            crate::types::refine::Term::MapValue { keys, values } => {
                terms.extend(keys.iter().flatten());
                terms.extend(values.iter().flatten());
            }
            crate::types::refine::Term::DataValue { fields, .. } => {
                terms.extend(fields.iter().flatten());
            }
            crate::types::refine::Term::Field(_, inner)
            | crate::types::refine::Term::Measure(_, inner)
            | crate::types::refine::Term::Neg(inner)
            | crate::types::refine::Term::Scale(_, inner) => terms.push(inner),
            crate::types::refine::Term::Add(left, right) => {
                terms.push(left);
                terms.push(right);
            }
        }
    }
    false
}

fn core(ty: &ITy) -> ITy {
    let mut ty = ty;
    while let ITy::Refined(r) = ty {
        ty = &r.base;
    }
    match ty {
        ITy::Con(c, args, ix) => ITy::Con(*c, args.iter().map(core).collect(), ix.clone()),
        ITy::App(h, args) => ITy::App(*h, args.iter().map(core).collect()),
        ITy::Fn(f) => {
            let mut f = *f.clone();
            f.params = f.params.iter().map(core).collect();
            f.ret = core(&f.ret);
            f.effect.failures = f.effect.failures.iter().map(core).collect();
            ITy::Fn(Box::new(f))
        }
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => ty.clone(),
        ITy::Refined(_) => ITy::Error,
    }
}

fn children(ty: &ITy) -> Vec<&ITy> {
    match ty {
        ITy::Con(_, args, _) | ITy::App(_, args) => args.iter().collect(),
        ITy::Fn(f) => f
            .params
            .iter()
            .chain(std::iter::once(&f.ret))
            .chain(&f.effect.failures)
            .collect(),
        ITy::Refined(r) => children(&r.base),
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => Vec::new(),
    }
}

fn flatten(ty: &ITy) -> Vec<Layers> {
    let mut out = Vec::new();
    let mut stack = vec![ty];
    while let Some(mut ty) = stack.pop() {
        let layer = if let ITy::Refined(r) = ty {
            let layer = Some(Layer {
                binder: r.binder.clone(),
                pred: crate::types::refine::SharedPred::clone(&r.pred),
            });
            ty = &r.base;
            layer
        } else {
            None
        };
        out.push(layer);
        stack.extend(children(ty).into_iter().rev());
    }
    out
}

fn overlay(ty: &ITy, layers: &mut impl Iterator<Item = Layers>) -> ITy {
    let layer = layers.next().flatten();
    let mut ty = ty;
    while let ITy::Refined(r) = ty {
        ty = &r.base;
    }
    let base = match ty {
        ITy::Con(c, args, ix) => ITy::Con(
            *c,
            args.iter().map(|t| overlay(t, layers)).collect(),
            ix.clone(),
        ),
        ITy::App(h, args) => ITy::App(*h, args.iter().map(|t| overlay(t, layers)).collect()),
        ITy::Fn(f) => {
            let mut f = *f.clone();
            f.params = f.params.iter().map(|t| overlay(t, layers)).collect();
            f.ret = overlay(&f.ret, layers);
            f.effect.failures = f
                .effect
                .failures
                .iter()
                .map(|t| overlay(t, layers))
                .collect();
            ITy::Fn(Box::new(f))
        }
        ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => ty.clone(),
        ITy::Refined(_) => ITy::Error,
    };
    match layer {
        Some(layer) => ITy::Refined(Box::new(IRefinedTy {
            base,
            binder: layer.binder,
            pred: layer.pred,
        })),
        None => base,
    }
}

impl LayerState {
    pub fn has_seed(&self) -> bool {
        self.seed(true)
    }
    /// 演算子の関係のほかに層の材料が無く、関係を読む後段も無い本体では、
    /// 演算子の規則を捨てる。関係を読むのは、篩付きの行き先への義務（その材料は
    /// 制約・組・規則の型の篩として現れる）と、照合する値の型から網羅性の領域を
    /// 絞る後検査（`Body::matches`・`Body::bindings`）だけである。どちらも無ければ
    /// 関係の層は受理・拒否・診断に届かないので、生成の時点に規則を作らなかった
    /// 本体と同じにして第二相に入らない（設計書 02-05「Determining refinement layers」）。
    pub fn drop_unread_operators(&mut self, readers: bool) {
        if !readers && !self.seed(false) {
            self.rules
                .retain(|rule| !matches!(rule.kind, LayerRule::Operator(_)));
        }
    }
    fn seed(&self, operators: bool) -> bool {
        self.tries
            .iter()
            .any(|(a, b)| a.has_refinement() || b.has_refinement())
            || self
                .try_returns
                .iter()
                .any(|record| record.target.has_refinement() || record.ret.has_refinement())
            || self.known.iter().any(|(_, ty)| ty.has_refinement())
            || self
                .pairs
                .iter()
                .any(|pair| pair.a.has_refinement() || pair.b.has_refinement())
            || self.lists.iter().any(|record| {
                record
                    .sources
                    .iter()
                    .any(|source| source.ty.has_refinement())
            })
            || self.rules.iter().any(|rule| match &rule.kind {
                LayerRule::Operator(_) => operators,
                LayerRule::Destination { ty } => ty.has_refinement(),
                LayerRule::ReturnErase { source }
                | LayerRule::TryError { source }
                | LayerRule::CallSignature { source, .. } => source.has_refinement(),
                LayerRule::Join { record } => record
                    .sources
                    .iter()
                    .any(|source| source.ty.has_refinement()),
            })
    }
    pub fn call_signature(
        &mut self,
        target: ITy,
        source: ITy,
        call: crate::base::NodeId,
        parameter: Option<usize>,
        arity: usize,
    ) {
        self.rules.push(Rule {
            target,
            kind: LayerRule::CallSignature {
                source,
                call,
                parameter,
                arity,
                partial: None,
            },
        });
    }
    /// 通常の射影の芯を保ち、層を復元するときだけ穴の束縛へ写す。
    pub fn map_partial_signature(
        &mut self,
        target: &ITy,
        telescope: crate::typeck::calls::HoleTelescope,
        projection: PartialProjection,
        span: crate::base::Span,
    ) {
        if let Some(rule) = self
            .rules
            .iter_mut()
            .rev()
            .find(|rule| rule.target == *target)
            && let LayerRule::CallSignature { partial, .. } = &mut rule.kind
        {
            *partial = Some(Box::new(PartialSignature {
                telescope,
                projection,
                span,
            }));
        }
    }
    /// パイプの右辺の穴から作る関数は、その場で左辺に一度だけ適用する。
    /// 名前に束縛した部分適用には印を付けず、元の戻り値の極性も変えない
    /// （設計書 02-05「Determining refinement layers」、01-02「Pipes」）。
    pub fn mark_immediate_pipe(&mut self, call: &CallExpr) {
        // 呼び出しの規則は制約を解く段で加わる場合もあるので、先にノードを記録する。
        self.immediate_pipes.insert(call.id);
        for arg in &call.args {
            if let Some(hole) = arg.placeholder() {
                self.immediate_pipe_holes.insert(hole.span);
            }
        }
    }
    pub fn has_immediate_pipes(&self) -> bool {
        !self.immediate_pipes.is_empty()
    }
    pub fn equal_pair(&mut self, a: ITy, b: ITy, reason: Reason) {
        self.pairs.push(RetainedPair {
            kind: PairKind::Equal,
            a,
            b,
            reason,
            checked: false,
            context: ValueCtxId(u32::MAX),
        });
    }

    pub fn retain(&mut self, ctx: &Body<'_, '_>, kind: PairKind, a: ITy, b: ITy, reason: Reason) {
        for (index, obligation) in ctx
            .refine_obligations
            .iter()
            .enumerate()
            .skip(self.indexed_obligations)
        {
            self.obligations
                .entry(obligation.reason.span)
                .or_default()
                .push(index);
        }
        self.indexed_obligations = ctx.refine_obligations.len();
        let obligation = (kind == PairKind::Flow)
            .then(|| {
                self.obligations
                    .get(&reason.span)
                    .into_iter()
                    .flatten()
                    .filter_map(|index| ctx.refine_obligations.get(*index))
                    .find(|o| o.from == a && o.to == b && o.reason == reason)
            })
            .flatten();
        self.pairs.push(RetainedPair {
            kind,
            a,
            b,
            reason,
            checked: obligation.is_some(),
            context: obligation.map_or(ValueCtxId(u32::MAX), |o| o.ctx),
        });
    }
    pub fn operator(&mut self, target: ITy, pending: PendingOperator) {
        self.rules.push(Rule {
            target,
            kind: LayerRule::Operator(Box::new(pending)),
        });
    }
    pub fn try_error(&mut self, target: ITy, source: ITy) {
        self.rules.push(Rule {
            target,
            kind: LayerRule::TryError { source },
        });
    }
    pub fn destination(&mut self, target: ITy, ty: ITy) {
        self.rules.push(Rule {
            target,
            kind: LayerRule::Destination { ty },
        });
    }
    pub fn solve_try_cores(&mut self, solver: &mut Solver) {
        for record in &mut self.try_returns {
            let source = solver.zonk(&record.target);
            let returned = solver.zonk(&record.ret);
            if let (ITy::Con(_, a, _), ITy::Con(_, b, _)) = (&source, &returned)
                && let (Some(error), Some(expected)) = (a.get(1), b.get(1))
            {
                record.core_failed = solver.core_equal(expected, error, &record.reason).is_err();
                solver.clear_escape();
            }
        }
    }

    /// 第一相の待ちと独立に、既存の要素の義務と展開の射影から合流を集める。
    /// 層の材料があると決まった後だけ処理し、材料のない本体には列を足さない。
    fn collect_lists(&mut self, ctx: &Body<'_, '_>) {
        let mut nodes = BTreeMap::new();
        for node in ctx.list_elements.keys().chain(&ctx.spread_lists) {
            let Some(ITy::Con(
                crate::types::TyCon::Builtin(crate::types::builtin::BuiltinTypeId::LIST),
                args,
                _,
            )) = ctx.expr_types.get(*node)
            else {
                continue;
            };
            let Some(ITy::Var(variable)) = args.first() else {
                continue;
            };
            let Some(span) = ctx.expr_spans.get(node) else {
                continue;
            };
            nodes.insert(*node, (*variable, *span));
        }
        let candidates: HashMap<_, _> = ctx
            .slot_values
            .iter()
            .filter_map(|slot| slot.obligation.map(|index| (index, &slot.candidate)))
            .collect();
        let mut spreads = BTreeMap::<_, Vec<_>>::new();
        for pair in &self.pairs {
            if pair.kind != PairKind::Base || pair.reason.kind != ReasonKind::ListSpread {
                continue;
            }
            let node = nodes
                .iter()
                .filter(|(_, (_, span))| {
                    span.file == pair.reason.span.file
                        && span.start <= pair.reason.span.start
                        && pair.reason.span.end <= span.end
                })
                .min_by_key(|(_, (_, span))| span.end.0.saturating_sub(span.start.0))
                .map(|(node, _)| *node);
            let Some(node) = node else { continue };
            let ITy::Con(_, args, _) = &pair.b else {
                continue;
            };
            let Some(element) = args.first() else {
                continue;
            };
            let context = ctx
                .refine_obligations
                .iter()
                .find(|obligation| obligation.reason == pair.reason && obligation.from == pair.a)
                .map_or(pair.context, |obligation| obligation.ctx);
            spreads.entry(node).or_default().push(JoinSource {
                ty: element.clone(),
                ctx: context,
                branch_ctx: context,
                never_returns: false,
                value: None,
                reason: pair.reason.clone(),
            });
        }
        for (node, (var, _)) in nodes {
            if ctx
                .joins
                .iter()
                .any(|record| record.list && record.var == var)
            {
                continue;
            }
            let mut sources = Vec::new();
            for index in ctx.list_elements.get(&node).into_iter().flatten().flatten() {
                let Some(obligation) = ctx.refine_obligations.get(*index) else {
                    continue;
                };
                // 要素自身の Arg は合流の前提ではない。生成時と同じ親の文脈を読む。
                let context = usize::try_from(obligation.ctx.0).ok()
                    .and_then(|index| ctx.value_contexts.get(index))
                    .filter(|context| matches!(context.entry, ValueCtxEntry::Arg { call, .. } if call == node))
                    .and_then(|context| context.parent)
                    .unwrap_or(obligation.ctx);
                sources.push(JoinSource {
                    ty: obligation.from.clone(),
                    ctx: context,
                    branch_ctx: context,
                    never_returns: false,
                    value: candidates.get(index).map(|candidate| (*candidate).clone()),
                    reason: obligation.reason.clone(),
                });
            }
            if let Some(mut expanded) = spreads.remove(&node) {
                sources.append(&mut expanded);
            }
            sources.sort_by_key(|source| source.reason.span.start);
            self.lists.push(JoinRecord {
                var,
                sources,
                list: true,
                list_node: Some(node),
                candidates: false,
                guide_node: None,
                match_guide: false,
            });
        }
    }

    /// 生成の時点ではまだ層の無かった呼び出しも、既存の呼び出し計画から読む。
    /// 芯の結果の変数を失わず、関門の前には層の保持だけの確保をしない（設計書 02-05「Determining refinement layers」）。
    fn collect_calls(&mut self, solver: &Solver, ctx: &Body<'_, '_>) {
        if ctx.call_plans.iter().next().is_none() {
            return;
        }
        // 元の resolve_arguments と同じく、呼ぶ値の生の型が Fn の位置を読む。
        // 構成子は CallPlan.direct_callee を持たないので、直接の関数だけでは足りない。
        let callees: HashSet<_> = ctx
            .expr_types
            .iter()
            .filter_map(|(node, ty)| {
                if !matches!(ty, ITy::Fn(_)) {
                    return None;
                }
                ctx.expr_spans
                    .get(&node)
                    .map(|span| (span.file, span.start))
            })
            .collect();
        let signatures: HashMap<_, _> = self
            .pairs
            .iter()
            .filter_map(|pair| {
                if pair.kind != PairKind::Equal || pair.reason.kind != ReasonKind::Call {
                    return None;
                }
                let ITy::Fn(function) = &pair.b else {
                    return None;
                };
                Some((
                    pair.reason.span,
                    (function.ret.clone(), pair.reason.clone()),
                ))
            })
            .collect();
        let mut results: BTreeSet<_> = self
            .pairs
            .iter()
            .filter_map(|pair| {
                if pair.kind == PairKind::Equal
                    && pair.reason.priority == Priority::Declared
                    && matches!(pair.reason.kind, ReasonKind::CallArg { .. })
                    && let ITy::Var(variable) = pair.b
                {
                    Some(variable.0)
                } else {
                    None
                }
            })
            .collect();
        for (node, plan) in ctx.call_plans.iter() {
            if !plan.hole_names.is_empty() {
                continue;
            }
            let Some(span) = ctx.expr_spans.get(&node) else {
                continue;
            };
            if plan.direct_callee.is_none() && !callees.contains(&(span.file, span.start)) {
                continue;
            }
            let Some((signature, reason)) = signatures.get(span) else {
                continue;
            };
            let Some(result @ ITy::Var(variable)) = ctx.expr_types.get(node) else {
                continue;
            };
            self.call_shapes.insert(*span);
            if results.insert(variable.0) {
                let mut reason = reason.clone();
                reason.kind = ReasonKind::CallArg { index: 0 };
                reason.priority = Priority::Declared;
                self.equal_pair(signature.clone(), result.clone(), reason);
            }
            // 篩の無い明示の行き先から、従来と同じ基の型引数を選ぶ。
            // 篩を含む行き先の一般化はここでは行わない。
            if let Some(destination) = ctx.expected_destinations.get(node)
                && !destination.has_refinement()
                && !solver.unresolved_type(destination)
            {
                self.destination(signature.clone(), destination.clone());
            }
        }
    }

    pub fn finish(&mut self, solver: &mut Solver, ctx: &mut Body<'_, '_>) {
        debug_assert!(
            !solver.skip_provenance,
            "L6: 篩の義務を判定する本体だけで層を決める"
        );
        self.collect_calls(solver, ctx);
        for index in 0..solver.vars.len() {
            let Ok(v) = u32::try_from(index) else {
                continue;
            };
            self.shapes
                .insert(Owner::Variable(v), core(&solver.zonk(&ITy::Var(TyVar(v)))));
        }
        let owners: Vec<_> = self.shapes.keys().copied().collect();
        for owner in owners {
            self.owner_atoms(owner);
        }
        let known = std::mem::take(&mut self.known);
        for (variable, fixed) in &known {
            let left = self.atoms(variable);
            let right = self.atoms(fixed);
            self.equate(&left, &right, false);
        }
        for (index, node) in solver.vars.iter().enumerate() {
            if !node.fixed {
                continue;
            }
            let Ok(v) = u32::try_from(index) else {
                continue;
            };
            if known.iter().any(|(known, _)| *known == ITy::Var(TyVar(v))) {
                continue;
            }
            let left = self.owner_atoms(Owner::Variable(v));
            if let Some(binding) = &node.binding {
                let right = self.atoms(binding);
                self.equate(&left, &right, false);
            }
        }

        for pair in std::mem::take(&mut self.pairs) {
            self.connect_pair(&pair);
            self.pairs.push(pair);
        }
        for (target, result) in std::mem::take(&mut self.tries) {
            let target_atoms = self.atoms(&target);
            let result_atoms = self.atoms(&result);
            if let Some(tail) = target_atoms.get(1..result_atoms.len().saturating_add(1)) {
                self.equate(tail, &result_atoms, false);
            }
        }
        // try の失敗型は対象から決め、戻り先とは同値化しない。
        // 同一性は書き戻し後の check_try_layers が検査する
        // （設計書 02-05「Determining refinement layers」）。
        self.collect_lists(ctx);
        for record in ctx.joins.iter().chain(&self.lists) {
            self.rules.push(Rule {
                target: ITy::Var(record.var),
                kind: LayerRule::Join {
                    record: record.clone(),
                },
            });
        }
        // 戻り値の消去の材料は解いた Base から移す。篩の無いラムダの生成で
        // 層の状態や列を確保しない（設計書 02-05「Determining refinement layers」）。内側も出どころとは別のセルにする。
        for pair in &self.pairs {
            if pair.kind == PairKind::Base && pair.reason.kind == ReasonKind::Return {
                self.rules.push(Rule {
                    target: pair.b.clone(),
                    kind: LayerRule::ReturnErase {
                        source: pair.a.clone(),
                    },
                });
            }
        }
        // 定数の明示した基の型は、従来の宣言優先の型引数の選択を保つ。
        // 結果と署名の同一性から型引数だけを選び、引数の義務は全て残す。
        for declared in &self.pairs {
            if declared.kind == PairKind::Flow
                && declared.reason.kind == ReasonKind::ConstValue
                && !declared.b.has_refinement()
            {
                for signature in &self.pairs {
                    if signature.kind == PairKind::Equal
                        && signature.b == declared.a
                        && signature.reason.priority == Priority::Declared
                        && matches!(signature.reason.kind, ReasonKind::CallArg { .. })
                    {
                        self.rules.push(Rule {
                            target: signature.a.clone(),
                            kind: LayerRule::Destination {
                                ty: declared.b.clone(),
                            },
                        });
                    }
                }
            }
        }
        for pair in &self.pairs {
            if matches!(pair.reason.kind, ReasonKind::RecordField { .. }) {
                let source = solver.value_shape(&pair.b);
                if source != pair.b {
                    self.rules.push(Rule {
                        target: pair.b.clone(),
                        kind: LayerRule::Destination { ty: source },
                    });
                }
            }
        }
        self.attach_rules();
        self.attach_checked_destinations(solver, ctx);
        self.attach_scopes();
        self.mark_invariant_cells(ctx);
        self.mark_default_arguments(ctx);
        self.decide(solver, ctx);
        self.check_partial_signatures(ctx);
        for pair in &self.pairs {
            if pair.kind != PairKind::Equal {
                continue;
            }
            let left = solver.zonk(&self.read_type(&pair.a));
            let right = solver.zonk(&self.read_type(&pair.b));
            // Fail の型は正規化した同じ型を要求する（CheckCompare.failSub）。
            // 使う側の上限を型引数の層へ移さず、書き戻した両側を検査する。
            if pair.reason.kind == ReasonKind::FailureType {
                if solver.finalize(&left, ctx.decls.resolved)
                    != solver.finalize(&right, ctx.decls.resolved)
                    && solver
                        .failure_reported
                        .insert((pair.reason.span, DiagCode::E0514))
                {
                    solver.failure(ctx, DiagCode::E0514, &left, &right, &pair.reason);
                }
                continue;
            }
            // 使う側の要求は層を共有しない（設計書 02-05「Destination-driven type arguments and element types」）。比較は芯の相が済ませた。
            if self.pair_is_use(pair) {
                continue;
            }
            if flatten(&left) != flatten(&right)
                && solver.finalize(&left, ctx.decls.resolved)
                    != solver.finalize(&right, ctx.decls.resolved)
            {
                if ctx.show_type_with(solver, &left) == ctx.show_type_with(solver, &right) {
                    // 表示で区別できない層の衝突。既存の注記を先に置き、行き先の位置を
                    // 足す（設計書 02-10「Diagnostic codes」）。
                    let mut diagnostic = ctx.refine_site_diagnostic(
                        crate::diag::DiagBuilder::new(DiagCode::E0474).primary(pair.reason.span),
                        &pair.reason,
                    );
                    diagnostic
                        .notes
                        .insert(0, text::HIDDEN_LAYER_CONFLICT.to_owned());
                    ctx.diagnostic(diagnostic);
                } else {
                    solver.pair_failure(ctx, DiagCode::E0401, &left, &right, &pair.reason);
                }
            }
        }
        for (index, _) in solver.vars.iter().enumerate() {
            let Ok(v) = u32::try_from(index) else {
                continue;
            };
            debug_assert_eq!(
                flatten(&solver.zonk(&ITy::Var(TyVar(v)))),
                flatten(&super::sanitize_value_scope(
                    &self.read_owner(Owner::Variable(v)),
                    0
                )),
                "L5: 書き戻しと義務の型"
            );
        }
        for ((Owner::Variable(variable), _), cell) in &self.cells {
            let root = self.root(*cell);
            if let Some(class) = self.classes.get(root)
                && (class.default_base
                    || class.default_base_hidden
                    || !class.fixed.is_empty()
                    || !class.destinations.is_empty())
            {
                solver.layer_excluded_vars.insert(*variable);
            }
        }
        for record in &self.try_returns {
            crate::typeck::effects::check_try_layers(ctx, solver, record);
        }
    }
    /// 生成時には見えなかった依存にも、同じ穴の検査と診断を適用する。
    #[inline(never)]
    fn check_partial_signatures(&self, ctx: &mut Body<'_, '_>) {
        for rule in &self.rules {
            let LayerRule::CallSignature {
                source, partial, ..
            } = &rule.kind
            else {
                continue;
            };
            let Some(PartialSignature {
                telescope,
                projection: PartialProjection::Result,
                span,
            }) = partial.as_deref()
            else {
                continue;
            };
            let ty = self.read_type(source);
            let mut base = &ty;
            while let ITy::Refined(refined) = base {
                base = &refined.base;
            }
            if let ITy::Fn(function) = base
                && let Err(failure) = telescope.signature(function)
            {
                crate::typeck::calls::report_unmappable_partial(ctx, *span, failure);
            }
        }
    }
    fn error_atoms(&mut self, ty: &ITy) -> Vec<Atom> {
        let shape = self.read_type(ty);
        let ITy::Con(_, args, _) = shape else {
            return Vec::new();
        };
        let (Some(success), Some(error)) = (args.first(), args.get(1)) else {
            return Vec::new();
        };
        let start = 1usize.saturating_add(flatten(success).len());
        let end = start.saturating_add(flatten(error).len());
        self.atoms(ty)
            .get(start..end)
            .map_or_else(Vec::new, <[Atom]>::to_vec)
    }
    fn root(&self, mut id: usize) -> usize {
        while let Some(class) = self.classes.get(id) {
            if class.parent == id {
                break;
            }
            id = class.parent;
        }
        id
    }

    fn owner_atoms(&mut self, owner: Owner) -> Vec<Atom> {
        let count = self.shapes.get(&owner).map_or(0, |t| flatten(t).len());
        (0..count)
            .map(|position| {
                let id = *self.cells.entry((owner, position)).or_insert_with(|| {
                    let id = self.classes.len();
                    self.classes.push(Class {
                        parent: id,
                        ..Class::default()
                    });
                    id
                });
                Atom::Cell(id)
            })
            .collect()
    }

    fn atoms(&mut self, ty: &ITy) -> Vec<Atom> {
        let mut result = Vec::new();
        let mut work = vec![ty];
        while let Some(ty) = work.pop() {
            match ty {
                ITy::Var(v) => result.extend(self.owner_atoms(Owner::Variable(v.0))),
                ITy::Refined(r) => {
                    let mut base = self.atoms(&r.base);
                    if let Some(top) = base.first_mut() {
                        *top = Atom::Fixed(Some(Layer {
                            binder: r.binder.clone(),
                            pred: crate::types::refine::SharedPred::clone(&r.pred),
                        }));
                    }
                    result.extend(base);
                }
                ITy::Con(..)
                | ITy::App(..)
                | ITy::Fn(_)
                | ITy::Param(_)
                | ITy::Rigid { .. }
                | ITy::Error => {
                    result.push(Atom::Fixed(None));
                    work.extend(children(ty).into_iter().rev());
                }
            }
        }
        result
    }

    fn equate(&mut self, left: &[Atom], right: &[Atom], skip_top: bool) {
        if left.len() != right.len() {
            return;
        }
        for (a, b) in left.iter().zip(right).skip(usize::from(skip_top)) {
            match (a, b) {
                (Atom::Cell(a), Atom::Cell(b)) => {
                    let a = self.root(*a);
                    let b = self.root(*b);
                    if a != b {
                        let (fixed, sources) = self
                            .classes
                            .get_mut(b)
                            .map(|c| (std::mem::take(&mut c.fixed), std::mem::take(&mut c.sources)))
                            .unwrap_or_default();
                        if let Some(c) = self.classes.get_mut(b) {
                            c.parent = a;
                        }
                        if let Some(c) = self.classes.get_mut(a) {
                            c.fixed.extend(fixed);
                            c.sources.extend(sources);
                        }
                    }
                }
                (Atom::Cell(id), Atom::Fixed(layer)) | (Atom::Fixed(layer), Atom::Cell(id)) => {
                    let id = self.root(*id);
                    if let Some(c) = self.classes.get_mut(id) {
                        c.fixed.push(layer.clone());
                    }
                }
                (Atom::Fixed(_), Atom::Fixed(_)) => {}
            }
        }
    }

    fn pair_is_use(&self, pair: &RetainedPair) -> bool {
        is_use(&pair.reason)
            || pair.reason.kind == ReasonKind::Call && self.call_shapes.contains(&pair.reason.span)
    }
    fn connect_pair(&mut self, pair: &RetainedPair) {
        let left = self.atoms(&pair.a);
        let right = self.atoms(&pair.b);
        match pair.kind {
            PairKind::Equal if !self.pair_is_use(pair) => self.equate(&left, &right, false),
            // Fail の型の等しさは、両側が推論のセルである位置だけを同じ類にする。handle の
            // 失敗の型が本体の raise の失敗の型と同じ層を読む。書いた型の層は類へ移さない。
            PairKind::Equal if pair.reason.kind == ReasonKind::FailureType => {
                if left.len() == right.len() {
                    for (a, b) in left.iter().zip(&right) {
                        if matches!((a, b), (Atom::Cell(_), Atom::Cell(_))) {
                            self.equate(std::slice::from_ref(a), std::slice::from_ref(b), false);
                        }
                    }
                }
            }
            PairKind::Equal => {}
            PairKind::Base if pair.reason.kind != ReasonKind::Return => {
                self.equate(&left, &right, true)
            }
            PairKind::Base => {}
            PairKind::Flow => {
                if left.len() != right.len() {
                    return;
                }
                let immediate_hole = matches!(pair.reason.kind, ReasonKind::CallArg { index: 0 })
                    && self.immediate_pipe_holes.contains(&pair.reason.span);
                for (a, b) in left.into_iter().zip(right) {
                    if let Atom::Cell(id) = b {
                        let id = self.root(id);
                        // 穴の仮引数と元の引数の同一の層への流れは、後から使う値の
                        // 循環ではない。その場で適用する場合だけ自己参照の辺を作らず、
                        // 元の Flow とその検査の義務は pairs に残す（02-05「Determining refinement layers」）。
                        if !immediate_hole
                            || !matches!(&a, Atom::Cell(from) if self.root(*from) == id)
                        {
                            let source_count = match &a {
                                Atom::Cell(from) if self.root(*from) != id => {
                                    let from = self.root(*from);
                                    self.classes
                                        .get(from)
                                        .map(|class| (from, class.sources.len()))
                                }
                                Atom::Cell(_) | Atom::Fixed(_) => None,
                            };
                            if let Some(c) = self.classes.get_mut(id) {
                                c.sources.push(Source {
                                    atom: a,
                                    checked: pair.checked,
                                    context: pair.context,
                                    reason: pair.reason.clone(),
                                });
                            }
                            debug_assert!(
                                source_count.is_none_or(|(from, before)| self
                                    .classes
                                    .get(from)
                                    .is_some_and(|class| class.sources.len() == before)),
                                "L3: 行き先から出どころへの辺"
                            );
                        }
                    }
                }
            }
        }
    }
    fn attach_rules(&mut self) {
        for index in 0..self.rules.len() {
            let Some(rule) = self.rules.get(index) else {
                continue;
            };
            let target = rule.target.clone();
            let atoms = self.atoms(&target);
            for (position, atom) in atoms.into_iter().enumerate() {
                if let Atom::Cell(id) = atom {
                    let root = self.root(id);
                    if let Some(class) = self.classes.get_mut(root) {
                        class.rules.push((index, position));
                    }
                }
            }
        }
    }
    /// 型の形の各原子の極性を、`atoms` と同じ前順で求める。変数は芯の形を辿るので、
    /// 変数の内側の位置の極性も行き先の候補と対応する。
    fn atom_polarities(&self, ty: &ITy, ctx: &Body<'_, '_>) -> Vec<Polarity> {
        let mut base = ty;
        while let ITy::Refined(refined) = base {
            base = &refined.base;
        }
        if let ITy::Var(variable) = base
            && let Some(shape) = self.shapes.get(&Owner::Variable(variable.0))
        {
            return polarities(shape, ctx);
        }
        polarities(ty, ctx)
    }

    /// 書き出す型引数・要素型だけに、検査の行き先から層を選ぶ。
    /// 合成した束縛と共有する位置、義務の無い辺を持つ位置は対象にしない
    /// （設計書 02-05「Destination-driven type arguments and element types」）。固定から逆向きに到達する位置だけを選び、
    /// 出どころの合流との循環を作らず外側から内側へ決める。
    #[inline(never)]
    fn attach_checked_destinations(&mut self, solver: &Solver, ctx: &Body<'_, '_>) {
        let mut eligible = HashSet::new();
        let mut protected = HashSet::new();
        let pairs = std::mem::take(&mut self.pairs);
        // 射影の変数も結果の等号に現れるが、署名が合成する型であり選び直せない。
        // 明示して書き出す型引数そのものから対象を取る（設計書 02-05「Destination-driven type arguments and element types」）。
        for (_, (arguments, _)) in ctx.type_args.iter() {
            for argument in arguments {
                if let IArg::Ty(ty) = argument {
                    for atom in self.atoms(ty) {
                        if let Atom::Cell(id) = atom {
                            eligible.insert(self.root(id));
                        }
                    }
                }
            }
        }
        for pair in &pairs {
            if pair.reason.kind == ReasonKind::Pattern
                && matches!(pair.kind, PairKind::Equal | PairKind::Base)
            {
                for atom in self.atoms(&pair.b) {
                    if let Atom::Cell(id) = atom {
                        protected.insert(self.root(id));
                    }
                }
            }
        }
        let lists: Vec<_> = ctx
            .joins
            .iter()
            .chain(&self.lists)
            .filter(|record| record.list)
            .map(|record| record.var)
            .collect();
        for variable in lists {
            for atom in self.owner_atoms(Owner::Variable(variable.0)) {
                if let Atom::Cell(id) = atom {
                    eligible.insert(self.root(id));
                }
            }
        }

        // 不変の行き先の規則は、パターンの保護より後に類を候補へ戻すことがある。
        // 書き出す型引数・要素型の集合は、保護を外す前のもので判定する。
        let seeds = eligible.clone();
        eligible.retain(|id| {
            !protected.contains(id)
                && self.classes.get(*id).is_some_and(|class| {
                    class.fixed.is_empty() && class.sources.iter().all(|source| source.checked)
                })
        });
        if seeds.is_empty() {
            self.pairs = pairs;
            return;
        }
        let mut candidates = BTreeMap::<usize, Vec<Atom>>::new();

        // 不変の位置の行き先は、値の辺がすべて正の位置の義務付きの流れであることを
        // 確かめてから、型引数の層として採る（設計書 02-05「Destination-driven type arguments and element types」）。
        let mut invariant_candidates = BTreeMap::<usize, Vec<Atom>>::new();
        let mut non_positive_incoming = HashSet::new();

        for pair in &pairs {
            if pair.kind != PairKind::Flow {
                continue;
            }
            let from = self.atoms(&pair.a);
            let to = self.atoms(&pair.b);
            let from_polarities = self.atom_polarities(&solver.zonk(&pair.a), ctx);
            let to_polarities = self.atom_polarities(&solver.zonk(&pair.b), ctx);
            if from.len() != to.len()
                || from.len() != from_polarities.len()
                || to.len() != to_polarities.len()
            {
                continue;
            }
            for ((from, to), (from_polarity, to_polarity)) in from
                .into_iter()
                .zip(to)
                .zip(from_polarities.into_iter().zip(to_polarities))
            {
                // 行き先の負の位置は型引数の下限、不変の位置は等号であり、
                // 入力を強める候補にはできない。不変の入力も元の型を固定する
                // （Ty.LeQ.dependentFn・TypeArgsLe）。
                if let Atom::Cell(id) = &from {
                    // 不変の位置の行き先は層が一つに揃うときだけ採る。値の辺が
                    // すべて正の位置の義務付きの流れであることは、下の
                    // non_positive_incoming で確かめる（F3）。
                    if pair.checked
                        && from_polarity == Polarity::Both
                        && to_polarity == Polarity::Both
                    {
                        invariant_candidates
                            .entry(self.root(*id))
                            .or_default()
                            .push(to.clone());
                    } else if from_polarity != Polarity::Positive
                        || to_polarity != Polarity::Positive
                    {
                        protected.insert(self.root(*id));
                    }
                }
                // 不変の位置の値の辺でも、値の型がまだ変数で、行き先から
                // 型引数を決められるなら、F3 の「固定した出どころ」ではない。
                let source_is_fixed = match &from {
                    Atom::Fixed(_) => true,
                    Atom::Cell(other) => self
                        .classes
                        .get(self.root(*other))
                        .is_some_and(|class| !class.fixed.is_empty()),
                };
                if let Atom::Cell(id) = &to {
                    if from_polarity == Polarity::Both || to_polarity == Polarity::Both {
                        protected.insert(self.root(*id));
                    }
                    if !pair.checked
                        || to_polarity == Polarity::Negative
                        || to_polarity == Polarity::Both && source_is_fixed
                    {
                        non_positive_incoming.insert(self.root(*id));
                    }
                }
                if !pair.checked
                    || from_polarity != Polarity::Positive
                    || to_polarity != Polarity::Positive
                {
                    continue;
                }
                if let Atom::Cell(id) = from {
                    let id = self.root(id);
                    if eligible.contains(&id)
                        && !matches!(&to, Atom::Cell(other) if self.root(*other) == id)
                    {
                        let to = match to {
                            Atom::Cell(other) => {
                                let other = self.root(other);
                                self.classes
                                    .get(other)
                                    .and_then(|class| class.fixed.first())
                                    .cloned()
                                    .map_or(Atom::Cell(other), Atom::Fixed)
                            }
                            fixed => fixed,
                        };
                        if matches!(&to, Atom::Fixed(layers) if layers_reference_outer_bound(layers))
                        {
                            protected.insert(id);
                            continue;
                        }
                        candidates.entry(id).or_default().push(to);
                    }
                }
            }
        }
        // 失敗型の同一性は check_try_layers が検査する。ここでは明示して
        // 書き出す型引数だけに、その検査先を候補として渡す。通常の候補と
        // 同じ eligible・checked・protected の条件を通し、合成した束縛や
        // パターン変数の層を戻り値から選び直さない（設計書 02-05「Determining refinement layers」）。
        let try_destinations: Vec<_> = self
            .try_returns
            .iter()
            .map(|record| (record.target.clone(), record.ret.clone()))
            .collect();
        for (target, ret) in try_destinations {
            let from = self.error_atoms(&target);
            let to = self.error_atoms(&ret);
            let shape = solver.zonk(&target);
            let ITy::Con(_, args, _) = shape else {
                continue;
            };
            let Some(error) = args.get(1) else {
                continue;
            };
            let variance = polarities(error, ctx);
            if from.len() != to.len() || from.len() != variance.len() {
                continue;
            }
            for ((from, to), polarity) in from.into_iter().zip(to).zip(variance) {
                let Atom::Cell(id) = from else {
                    continue;
                };
                let id = self.root(id);
                if polarity != Polarity::Positive {
                    protected.insert(id);
                    continue;
                }
                if eligible.contains(&id)
                    && !matches!(&to, Atom::Cell(other) if self.root(*other) == id)
                {
                    let to = match to {
                        Atom::Cell(other) => {
                            let other = self.root(other);
                            self.classes
                                .get(other)
                                .and_then(|class| class.fixed.first())
                                .cloned()
                                .map_or(Atom::Cell(other), Atom::Fixed)
                        }
                        fixed => fixed,
                    };
                    if matches!(&to, Atom::Fixed(layers) if layers_reference_outer_bound(layers)) {
                        protected.insert(id);
                        continue;
                    }
                    candidates.entry(id).or_default().push(to);
                }
            }
        }

        // 不変の位置の行き先は、値の辺がすべて正の位置の義務付きの流れで、
        // 行き先の層が一つに揃うときにだけ採る。層がまだ変数の行き先も、
        // 固定の層までの距離を測る既存の順序に渡す（設計書 02-05
        // 「Destination-driven type arguments and element types」）。
        let mut invariant_selected = BTreeMap::new();
        for (id, destinations) in invariant_candidates {
            if !seeds.contains(&id) {
                continue;
            }
            let Some(class) = self.classes.get(id) else {
                continue;
            };
            if !class.fixed.is_empty() || class.sources.iter().any(|source| !source.checked) {
                continue;
            }
            if non_positive_incoming.contains(&id) {
                protected.insert(id);
                continue;
            }
            // 既に固定した層へ向かう行き先は、固定の層として読む。まだ決まって
            // いない行き先は、距離を測る既存の順序にセルのまま渡す。
            let mut normalized = Vec::with_capacity(destinations.len());
            let mut valid = true;
            for atom in destinations {
                let atom = match atom {
                    Atom::Cell(other) => {
                        let other = self.root(other);
                        match self
                            .classes
                            .get(other)
                            .and_then(|class| class.fixed.first().cloned())
                            .flatten()
                        {
                            Some(layer) => Atom::Fixed(Some(layer)),
                            None => Atom::Cell(other),
                        }
                    }
                    fixed => fixed,
                };
                // 層の無い行き先と、自分自身へ戻る行き先は対象から外す。
                match &atom {
                    Atom::Fixed(None) => valid = false,
                    Atom::Cell(other) => valid &= self.root(*other) != id,
                    Atom::Fixed(Some(layer)) => {
                        valid &= !layers_reference_outer_bound(&Some(layer.clone()));
                    }
                }
                normalized.push(atom);
            }
            if !valid {
                protected.insert(id);
                continue;
            }
            protected.remove(&id);
            invariant_selected.insert(id, normalized);
        }

        // 不変の行き先がある類は、その層を型引数にし、正・負の位置の行き先は
        // 第三相の元の義務で検査する。正の位置の候補とは混ぜない。
        candidates.retain(|id, _| !invariant_selected.contains_key(id));
        for (id, destinations) in invariant_selected {
            candidates.insert(id, destinations);
        }
        candidates.retain(|id, _| !protected.contains(id));
        self.pairs = pairs;
        // 固定の層までの最短距離を幅優先で求める。距離の減る辺だけを依存に
        // 採るので、型引数が複数の位置に現れても行き先どうしの循環を作らない。
        // 残りの行き先への適合も第三相の元の義務で検査する（設計書 02-05「Destination-driven type arguments and element types」）。
        let mut distances = HashMap::new();
        let mut dependents = HashMap::<usize, Vec<usize>>::new();
        let mut queue = VecDeque::new();
        for (id, destinations) in &candidates {
            for atom in destinations {
                match atom {
                    Atom::Fixed(Some(_)) => {
                        if distances.insert(*id, 1usize).is_none() {
                            queue.push_back(*id);
                        }
                    }
                    Atom::Cell(other) => dependents.entry(self.root(*other)).or_default().push(*id),
                    Atom::Fixed(None) => {}
                }
            }
        }
        while let Some(id) = queue.pop_front() {
            let Some(distance) = distances.get(&id).copied() else {
                continue;
            };
            for dependent in dependents.get(&id).into_iter().flatten() {
                if !distances.contains_key(dependent) {
                    distances.insert(*dependent, distance.saturating_add(1));
                    queue.push_back(*dependent);
                }
            }
        }
        for (id, destinations) in candidates {
            if let Some(distance) = distances.get(&id) {
                let checks = destinations.clone();
                let destinations = destinations
                    .into_iter()
                    .filter(|atom| match atom {
                        Atom::Fixed(layer) => layer.is_some(),
                        Atom::Cell(other) => distances
                            .get(&self.root(*other))
                            .is_some_and(|other| other < distance),
                    })
                    .collect();
                if let Some(class) = self.classes.get_mut(id) {
                    class.destinations = destinations;
                    class.destination_checks = checks;
                }
            }
        }
    }

    fn atom_layer(&self, atom: &Atom) -> Layers {
        match atom {
            Atom::Fixed(layer) => layer.clone(),
            Atom::Cell(id) => self
                .classes
                .get(self.root(*id))
                .and_then(|c| c.decided.clone()),
        }
    }

    fn attach_scopes(&mut self) {
        for index in 0..self.scopes.len() {
            let Some((ty, _)) = self.scopes.get(index) else {
                continue;
            };
            let ty = ty.clone();
            let failure = self.failure_scopes.contains(&index);
            // 頂上と入れ子を同じセルの列で扱う。Equal で共有する位置の全てが、
            // 範囲の外へ出せる層だけを読む（設計書 02-05「Closing call result types」）。
            for atom in self.atoms(&ty) {
                if let Atom::Cell(id) = atom {
                    let root = self.root(id);
                    if let Some(class) = self.classes.get_mut(root) {
                        class.scopes.push(index);
                        class.failure_scoped |= failure;
                    }
                }
            }
        }
    }

    fn layer_in_scope(&self, ctx: &Body<'_, '_>, id: usize, layer: &Layers) -> bool {
        let Some(layer) = layer else {
            return true;
        };
        let Some(class) = self.classes.get(id) else {
            return false;
        };
        for index in &class.scopes {
            let Some((_, context)) = self.scopes.get(*index) else {
                return false;
            };
            let mut context = *context;
            let mut locals = Vec::new();
            crate::typeck::context::pred_free_locals(&layer.pred, &mut locals);
            while !locals.is_empty() {
                let Some(entry) = context
                    .and_then(|id| usize::try_from(id.0).ok())
                    .and_then(|index| ctx.value_contexts.get(index))
                else {
                    return false;
                };
                if let ValueCtxEntry::Binding { binding, .. } = &entry.entry {
                    locals.retain(|local| local != binding);
                }
                context = entry.parent;
            }
        }
        true
    }

    fn read_owner(&self, owner: Owner) -> ITy {
        let Some(shape) = self.shapes.get(&owner) else {
            return ITy::Error;
        };
        let mut layers = (0..flatten(shape).len()).map(|position| {
            self.cells
                .get(&(owner, position))
                .and_then(|id| self.atom_layer(&Atom::Cell(*id)))
        });
        overlay(shape, &mut layers)
    }

    fn read_type(&self, ty: &ITy) -> ITy {
        match ty {
            ITy::Var(v) => self.read_owner(Owner::Variable(v.0)),
            ITy::Refined(r) => ITy::Refined(Box::new(IRefinedTy {
                base: self.read_type(&r.base),
                binder: r.binder.clone(),
                pred: crate::types::refine::SharedPred::clone(&r.pred),
            })),
            ITy::Con(c, args, ix) => ITy::Con(
                *c,
                args.iter().map(|t| self.read_type(t)).collect(),
                ix.clone(),
            ),
            ITy::App(h, args) => ITy::App(*h, args.iter().map(|t| self.read_type(t)).collect()),
            ITy::Fn(f) => {
                let mut f = *f.clone();
                f.params = f.params.iter().map(|t| self.read_type(t)).collect();
                f.ret = self.read_type(&f.ret);
                f.effect.failures = f
                    .effect
                    .failures
                    .iter()
                    .map(|t| self.read_type(t))
                    .collect();
                ITy::Fn(Box::new(f))
            }
            ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => ty.clone(),
        }
    }

    fn dependencies(&self, rule: &LayerRule) -> Vec<usize> {
        let owners: Vec<_> = match rule {
            LayerRule::Operator(_) => Vec::new(),
            LayerRule::CallSignature { source, .. } => variable_owners(source),
            LayerRule::Join { record } => record
                .sources
                .iter()
                .flat_map(|s| variable_owners(&s.ty))
                .collect(),
            LayerRule::ReturnErase { source } | LayerRule::TryError { source } => {
                variable_owners(source)
            }
            LayerRule::Destination { ty } => variable_owners(ty),
        };
        owners
            .into_iter()
            .flat_map(|owner| {
                self.cells
                    .range((owner, 0)..=(owner, usize::MAX))
                    .map(|(_, id)| self.root(*id))
            })
            .collect()
    }
    /// 生の型のセルの配置と同じ前順で極性を辿る。芯の深い写しの中でも、セルの類に
    /// 印を付けるので、署名の型引数と式の型が同じ選択を読む（設計書 02-05「Determining refinement layers」）。
    fn mark_invariant_cells(&mut self, ctx: &Body<'_, '_>) {
        let shapes = std::mem::take(&mut self.shapes);
        for (owner, shape) in &shapes {
            if children(shape).is_empty() {
                continue;
            }
            for (position, polarity) in polarities(shape, ctx).into_iter().enumerate() {
                if polarity == Polarity::Both
                    && let Some(id) = self.cells.get(&(*owner, position))
                {
                    let root = self.root(*id);
                    if let Some(class) = self.classes.get_mut(root) {
                        class.invariant = true;
                    }
                }
            }
        }
        self.shapes = shapes;
    }

    /// 引数の元の型や固定した層は変更せず、選べる型引数の類を印す。
    /// 不変の位置の型引数を実引数の型から決めるときは、頂上の層を外して基の型で
    /// 決める。内側の層は、隠れた束縛（`$n`）を読む層だけを外す。隠れた束縛は
    /// 値でない引数を出す段が作った局所であり、その層を型引数に残すと、後で別の値を
    /// 書き込む義務が、利用者が書いたわけではない層の有無で断られるためである。
    /// 利用者が書いた篩の層（定数や名前の局所を読む層、注釈の層）は残すことで、
    /// 取り出した値の篩を型の主張に使える
    /// （設計書 02-05「Determining refinement layers」）。
    #[inline(never)]
    fn mark_default_arguments(&mut self, ctx: &Body<'_, '_>) {
        let defaults = non_positive_result_arguments(ctx, &self.rules, &self.immediate_pipes);
        if defaults.is_empty() {
            return;
        }
        let mut annotated = HashSet::new();
        let pairs = std::mem::take(&mut self.pairs);
        for pair in &pairs {
            if pair.kind == PairKind::Flow {
                let from = self.atoms(&pair.a);
                let to = self.atoms(&pair.b);
                let polarities = polarities(&self.read_type(&pair.b), ctx);
                for ((from, to), polarity) in from.into_iter().zip(to).zip(polarities) {
                    // 既存の引数の負・不変の内側は、忘却で適合させられない。
                    if polarity != Polarity::Positive
                        && let Atom::Cell(to) = &to
                    {
                        let root = self.root(*to);
                        if !matches!(&from, Atom::Cell(from) if self.root(*from) == root) {
                            annotated.insert(root);
                        }
                    }
                    if self.atom_has_destination(&to)
                        && let Atom::Cell(from) = from
                    {
                        annotated.insert(self.root(from));
                    }
                }
            } else if pair.kind == PairKind::Equal && pair.reason.kind == ReasonKind::FailureType {
                // Fail の型は正規化した等しさで比べる（CheckCompare.failSub）。宣言や
                // 既にある Fail の型が篩を固定していれば、効果に現れる型引数はその型に
                // 決まるので、基の型へ既定化しない。基の型どうしなら既定化を続ける
                // （設計書 02-05「Determining refinement layers」）。
                let left = self.atoms(&pair.a);
                let right = self.atoms(&pair.b);
                for (left, right) in left.into_iter().zip(right) {
                    for (fixed, other) in [(&left, &right), (&right, &left)] {
                        if self.atom_has_fixed_layer(fixed)
                            && let Atom::Cell(other) = other
                        {
                            annotated.insert(self.root(*other));
                        }
                    }
                }
            }
        }
        self.pairs = pairs;
        for variable in defaults {
            // 頂上のセルだけを今までどおり基にする。内側のセルは選んだ層が隠れた
            // 束縛を読むときだけ基にする印を付ける。固定した層は
            // `decide_components` が先に守る。
            let cells: Vec<(usize, usize)> = self
                .cells
                .range((Owner::Variable(variable), 0)..=(Owner::Variable(variable), usize::MAX))
                .map(|((_, position), id)| (*position, self.root(*id)))
                .collect();
            for (position, root) in cells {
                if position == 0 {
                    if !annotated.contains(&root)
                        && let Some(class) = self.classes.get_mut(root)
                    {
                        class.default_base = true;
                    }
                } else if let Some(class) = self.classes.get_mut(root) {
                    class.default_base_hidden = true;
                }
            }
        }
    }

    /// 選んだ層が、値でない引数を出す段が作った隠れた束縛（`$n`）を読むか。
    /// 名前の無い局所として表示から消える層であり、型引数に残すと後の義務が
    /// 利用者の書いた篩ではない層で断られる。定数や名前の局所を読む層は対象でない
    /// （設計書 02-05「Determining refinement layers」）。
    fn layer_reads_hidden_binding(ctx: &Body<'_, '_>, layer: &Layers) -> bool {
        let Some(layer) = layer else {
            return false;
        };
        let mut locals = Vec::new();
        crate::typeck::context::pred_free_locals(&layer.pred, &mut locals);
        locals.iter().any(|binding| {
            ctx.decls
                .resolved
                .bindings
                .get(*binding)
                .is_some_and(|info| info.name.starts_with(crate::pipeline::hoist::HIDDEN_PREFIX))
        })
    }

    /// 原子が行き先の規則で層を選ぶ類のセルか。固定の層を持つセルと、
    /// 行き先から決める候補を持つセルは、注釈の層が流れる先として扱う
    /// （設計書 02-05「Destination-driven type arguments and element types」）。
    fn atom_has_destination(&self, atom: &Atom) -> bool {
        match atom {
            Atom::Fixed(layer) => layer.is_some(),
            Atom::Cell(id) => self.classes.get(self.root(*id)).is_some_and(|class| {
                class.fixed.iter().any(Option::is_some)
                    || class
                        .destinations
                        .iter()
                        .any(|atom| !matches!(atom, Atom::Fixed(None)))
            }),
        }
    }

    /// 原子が篩の層を固定しているか（固定の層か、固定の層を持つ類のセル）。
    fn atom_has_fixed_layer(&self, atom: &Atom) -> bool {
        match atom {
            Atom::Fixed(layer) => layer.is_some(),
            Atom::Cell(id) => self
                .classes
                .get(self.root(*id))
                .is_some_and(|class| class.fixed.iter().any(Option::is_some)),
        }
    }

    fn atom_is_operator(&self, atom: &Atom) -> bool {
        match atom {
            Atom::Cell(id) => self
                .classes
                .get(self.root(*id))
                .is_some_and(|c| c.decided_operator),
            Atom::Fixed(_) => false,
        }
    }

    fn sources_are_operator(&self, sources: &[Source], selected: &Layers) -> bool {
        let Some(_) = selected else {
            return false;
        };
        let mut found = false;
        for source in sources {
            if self.atom_layer(&source.atom) == *selected {
                if !self.atom_is_operator(&source.atom) {
                    return false;
                }
                found = true;
            }
        }
        found
    }

    /// 型の形は変えず、各位置の層の由来だけを読む。明示された篩は、演算子の述語と
    /// 同じ字面でも利用者の層として残す（設計書 02-05「Determining refinement layers」）。
    fn operator_flags(&self, ty: &ITy) -> Vec<bool> {
        let mut flags = Vec::new();
        let mut work = vec![ty];
        while let Some(ty) = work.pop() {
            match ty {
                ITy::Var(v) => {
                    let owner = Owner::Variable(v.0);
                    let count = self.shapes.get(&owner).map_or(0, |t| flatten(t).len());
                    flags.extend((0..count).map(|position| {
                        self.cells
                            .get(&(owner, position))
                            .is_some_and(|id| self.atom_is_operator(&Atom::Cell(*id)))
                    }));
                }
                ITy::Refined(r) => {
                    let mut base = self.operator_flags(&r.base);
                    if let Some(top) = base.first_mut() {
                        *top = false;
                    }
                    flags.extend(base);
                }
                ITy::Con(..)
                | ITy::App(..)
                | ITy::Fn(_)
                | ITy::Param(_)
                | ITy::Rigid { .. }
                | ITy::Error => {
                    flags.push(false);
                    work.extend(children(ty).into_iter().rev());
                }
            }
        }
        flags
    }

    fn rule_is_operator(&self, index: usize, position: usize, selected: &Layers) -> bool {
        if selected.is_none() {
            return false;
        }
        let Some(rule) = self.rules.get(index) else {
            return false;
        };
        match &rule.kind {
            LayerRule::Operator(_) => position == 0,
            LayerRule::TryError { .. } => false,
            LayerRule::Destination { ty } | LayerRule::ReturnErase { source: ty } => self
                .operator_flags(ty)
                .get(position)
                .copied()
                .unwrap_or(false),
            LayerRule::CallSignature {
                source,
                parameter,
                partial,
                ..
            } => {
                let ty = self.read_type(source);
                let mut base = &ty;
                while let ITy::Refined(r) = base {
                    base = &r.base;
                }
                let ITy::Fn(f) = base else {
                    return false;
                };
                if let Some(partial) = partial {
                    return partial
                        .source_position(f, position)
                        .and_then(|position| self.operator_flags(source).get(position).copied())
                        .unwrap_or(false);
                }
                let offset = f
                    .params
                    .iter()
                    .take(parameter.unwrap_or(f.params.len()))
                    .fold(1usize, |n, ty| n.saturating_add(flatten(ty).len()));
                self.operator_flags(source)
                    .get(offset.saturating_add(position))
                    .copied()
                    .unwrap_or(false)
            }
            LayerRule::Join { record } => {
                let mut found = false;
                for source in &record.sources {
                    let ty = self.read_type(&source.ty);
                    if flatten(&ty).get(position) == Some(selected) {
                        if !self
                            .operator_flags(&source.ty)
                            .get(position)
                            .copied()
                            .unwrap_or(false)
                        {
                            return false;
                        }
                        found = true;
                    }
                }
                found
            }
        }
    }

    fn decision_graph(
        &self,
        roots: &[usize],
    ) -> (BTreeMap<usize, BTreeSet<usize>>, Vec<Vec<usize>>) {
        let mut edges = BTreeMap::<usize, BTreeSet<usize>>::new();
        for id in roots {
            let Some(class) = self.classes.get(*id) else {
                continue;
            };
            let mut deps = BTreeSet::new();
            if !class.destinations.is_empty() {
                for destination in &class.destinations {
                    if let Atom::Cell(id) = destination {
                        deps.insert(self.root(*id));
                    }
                }
                edges.insert(*id, deps);
                continue;
            }
            for source in &class.sources {
                if let Atom::Cell(id) = source.atom {
                    deps.insert(self.root(id));
                }
            }
            for (rule, _) in &class.rules {
                if let Some(rule) = self.rules.get(*rule) {
                    deps.extend(self.dependencies(&rule.kind));
                }
            }
            edges.insert(*id, deps);
        }
        let components = components(roots, &edges);
        (edges, components)
    }

    /// 全ての行き先が同じ層でなければ、出どころの規則へ戻す。
    /// 層なしの行き先と、距離が減らず依存に採らなかった行き先も検査する。
    /// 除いた類は復活させないので、この再計算は有限回で止まる。
    fn reject_conflicting_destinations(&mut self) -> bool {
        let rejected: Vec<_> = self
            .classes
            .iter()
            .enumerate()
            .filter_map(|(id, class)| {
                (!class.destinations.is_empty()
                    && (class.decided.is_none()
                        || class
                            .destination_checks
                            .iter()
                            .any(|atom| self.atom_layer(atom) != class.decided)))
                .then_some(id)
            })
            .collect();
        for id in &rejected {
            if let Some(class) = self.classes.get_mut(*id) {
                class.destinations.clear();
                class.destination_checks.clear();
            }
        }
        !rejected.is_empty()
    }

    fn decide(&mut self, solver: &mut Solver, ctx: &Body<'_, '_>) {
        let roots: Vec<_> = (0..self.classes.len())
            .filter(|id| self.root(*id) == *id)
            .collect();
        // 類ごとの最初のセルを一度だけ求める。`join_sources` が類ごとに全てのセルを
        // 先頭から探すと、セルの数と類の数の積で時間が増える（文の数の二乗）。
        // `decide` の中ではセルを足さず（`owner_atoms` を呼ばない）、類を結ばない
        // （`equate` を呼ばない）ので、表は `decide` の間ずっと正しい。
        let mut class_cells = BTreeMap::new();
        for (cell, id) in &self.cells {
            class_cells.entry(self.root(*id)).or_insert(*cell);
        }
        self.class_cells = class_cells;
        let (mut edges, mut components) = self.decision_graph(&roots);
        let mut variables_by_class = BTreeMap::<usize, BTreeSet<u32>>::new();
        for ((owner, _), id) in &self.cells {
            let Owner::Variable(variable) = owner;
            {
                variables_by_class
                    .entry(self.root(*id))
                    .or_default()
                    .insert(*variable);
            }
        }
        let has_class_variable = ctx.constraints.iter().any(|c| {
            matches!(
                c,
                Constraint::Class {
                    arg: IClassArg::Ty(ITy::Var(_)),
                    ..
                }
            )
        });
        if !has_class_variable
            && self
                .classes
                .iter()
                .all(|class| class.destinations.is_empty())
        {
            self.decide_components(
                solver,
                ctx,
                &components,
                &edges,
                &variables_by_class,
                &BTreeSet::new(),
            );
            return;
        }
        // 候補の計算では、合流の証明に決定済みの出どころの型を見せる必要がある。
        // 芯の束縛を保管し、作業用の束縛でだけ決め直す。実際の書き戻しは型クラスの
        // 選択も終わってから一度行う（設計書 02-05「Determining refinement layers」）。
        let cores = std::mem::take(&mut solver.vars);
        solver.vars = cores
            .iter()
            .map(|node| super::Var {
                parent: node.parent,
                fixed: node.fixed,
                binding: node.binding.clone(),
                clauses: node.clauses.clone(),
                constrained: node.constrained,
            })
            .collect();
        let mut erased = BTreeSet::new();
        loop {
            self.decide_components(
                solver,
                ctx,
                &components,
                &edges,
                &variables_by_class,
                &erased,
            );
            if self.reject_conflicting_destinations() {
                (edges, components) = self.decision_graph(&roots);
            } else if !has_class_variable || !self.select_class_cores(solver, ctx, &mut erased) {
                break;
            }
            // 落とす類は増えるだけであり、層を復元する規則は繰り返しても復活させない。
            // 後続の型と合流を同じ選択で計算し直し、結果だけが元の篩を取り戻すのを防ぐ。
            for (node, original) in solver.vars.iter_mut().zip(&cores) {
                node.parent = original.parent;
                node.binding = original.binding.clone();
            }
            for class in &mut self.classes {
                class.decided = None;
                class.decided_operator = false;
                class.cyclic = false;
            }
        }
        let selected = std::mem::replace(&mut solver.vars, cores);
        for (node, selected) in solver.vars.iter_mut().zip(selected) {
            node.parent = selected.parent;
            node.binding = selected.binding;
        }
    }

    fn select_class_cores(
        &self,
        solver: &Solver,
        ctx: &Body<'_, '_>,
        erased: &mut BTreeSet<usize>,
    ) -> bool {
        let mut changed = false;
        for constraint in &ctx.constraints {
            let Constraint::Class {
                class,
                arg: IClassArg::Ty(ITy::Var(variable)),
                ..
            } = constraint
            else {
                continue;
            };
            let owner = Owner::Variable(variable.0);
            let layered = self.read_owner(owner);
            if !layered.has_refinement() {
                continue;
            }
            let base = core(&layered);
            if !crate::typeck::traits::can_infer_core(ctx, solver, *class, &layered, &base) {
                continue;
            }
            // Equal が合わせた類を全て同じ選択にする。引数の流れは別の辺なので
            // 元の篩を残し、第三相が基の型への適合を引き続き確かめる（設計書 02-05「Determining refinement layers」）。
            for (_, id) in self.cells.range((owner, 0)..=(owner, usize::MAX)) {
                changed |= erased.insert(self.root(*id));
            }
        }
        changed
    }

    fn decide_components(
        &mut self,
        solver: &mut Solver,
        ctx: &Body<'_, '_>,
        components: &[Vec<usize>],
        edges: &BTreeMap<usize, BTreeSet<usize>>,
        variables_by_class: &BTreeMap<usize, BTreeSet<u32>>,
        erased: &BTreeSet<usize>,
    ) {
        for component in components {
            let cyclic = component.len() > 1
                || component
                    .first()
                    .is_some_and(|id| edges.get(id).is_some_and(|deps| deps.contains(id)));
            // 循環の固定は先に決め、固定でない類を一貫して層なしにする。
            for id in component {
                if let Some(class) = self.classes.get_mut(*id) {
                    class.cyclic = cyclic;
                }
                self.decide_fixed(*id);
            }
            for id in component.iter().copied() {
                if erased.contains(&id) {
                    if let Some(class) = self.classes.get_mut(id) {
                        class.decided = None;
                        class.decided_operator = false;
                    }
                    continue;
                }
                let Some(class) = self.classes.get(id) else {
                    continue;
                };
                if !class.fixed.is_empty() {
                    continue;
                }
                // 内側の位置では、選んだ層が隠れた束縛を読むときだけ基にする。
                let hidden_only = class.default_base_hidden;
                // 型引数の選択だけを基にする。元の Flow とその義務は後段へ残す。
                if class.default_base {
                    if let Some(class) = self.classes.get_mut(id) {
                        class.decided = None;
                        class.decided_operator = false;
                    }
                    continue;
                }
                if cyclic || class.sources.iter().any(|source| !source.checked) {
                    continue;
                }
                if let Some(first) = class.destinations.first() {
                    let selected = self.atom_layer(first);
                    if class
                        .destinations
                        .iter()
                        .any(|atom| self.atom_layer(atom) != selected)
                    {
                        continue;
                    }
                    let selected =
                        if hidden_only && Self::layer_reads_hidden_binding(ctx, &selected) {
                            None
                        } else {
                            selected
                        };
                    if let Some(class) = self.classes.get_mut(id) {
                        class.decided = selected;
                    }
                    continue;
                }
                let rules = class.rules.clone();
                let mut sources = class.sources.clone();
                let invariant = class.invariant;
                let failure_scoped = class.failure_scoped;
                // 元の出どころの頂上は保ち、この位置への寄与だけを層なしにする。
                for source in &mut sources {
                    let operator = self.atom_is_operator(&source.atom);
                    if (operator || failure_scoped)
                        && ((operator && invariant)
                            || !self.layer_in_scope(ctx, id, &self.atom_layer(&source.atom)))
                    {
                        source.atom = Atom::Fixed(None);
                    }
                }
                let mut selected = None;
                let mut selected_operator = false;
                let mut has_rule = false;
                let mut ordered = rules;
                ordered.sort_by_key(|(rule, _)| {
                    !matches!(
                        self.rules.get(*rule).map(|r| &r.kind),
                        Some(LayerRule::Destination { .. })
                    )
                });
                for (rule, position) in ordered {
                    let value = self.evaluate_rule(solver, ctx, rule);
                    let mut layer = flatten(&value).get(position).cloned().flatten();
                    let mut operator = self.rule_is_operator(rule, position, &layer);
                    if (operator && (invariant || !self.layer_in_scope(ctx, id, &layer)))
                        || (failure_scoped && !self.layer_in_scope(ctx, id, &layer))
                    {
                        layer = None;
                        operator = false;
                    }
                    if !has_rule {
                        selected = layer;
                        selected_operator = operator;
                        has_rule = true;
                    }
                }
                if !has_rule && sources.iter().all(|s| s.checked) {
                    selected = self.join_sources(solver, ctx, id, &sources);
                    selected_operator = self.sources_are_operator(&sources, &selected);
                }
                if hidden_only && Self::layer_reads_hidden_binding(ctx, &selected) {
                    selected = None;
                    selected_operator = false;
                }
                if let Some(class) = self.classes.get_mut(id) {
                    class.decided = selected;
                    class.decided_operator = selected_operator;
                }
            }
            // 合流の含意が読む値の文脈にも、決めた層を反映する。書き戻す先は
            // 本番の Solver であり、事実・義務・出力が同じ束縛を読む（設計書 02-05「Determining refinement layers」）。
            let variables: BTreeSet<_> = component
                .iter()
                .filter_map(|id| variables_by_class.get(id))
                .flatten()
                .copied()
                .collect();
            for variable in variables {
                let ty = self.read_owner(Owner::Variable(variable));
                if ty != ITy::Var(TyVar(variable))
                    && let Some(node) = usize::try_from(variable)
                        .ok()
                        .and_then(|index| solver.vars.get_mut(index))
                {
                    node.parent = variable;
                    node.binding = Some(super::sanitize_value_scope(&ty, 0));
                }
            }
        }
    }

    fn decide_fixed(&mut self, id: usize) {
        if let Some(class) = self.classes.get_mut(id)
            && let Some(first) = class.fixed.first()
        {
            class.decided = first.clone();
            class.decided_operator = false;
        }
    }

    fn join_sources(
        &self,
        solver: &Solver,
        ctx: &Body<'_, '_>,
        id: usize,
        sources: &[Source],
    ) -> Layers {
        sources.first()?;
        // 類に属するセルのうち `cells` の順で最初のもの（`decide` の初めに作った表）。
        let (owner, position) = self.class_cells.get(&id).copied()?;
        let shape = self.shapes.get(&owner)?;
        let mut nodes = vec![shape];
        let mut cursor = 0usize;
        let mut base = None;
        while let Some(node) = nodes.pop() {
            if cursor == position {
                base = Some(core(node));
                break;
            }
            cursor = cursor.saturating_add(1);
            nodes.extend(children(node).into_iter().rev());
        }
        let base = base?;
        let sources = sources
            .iter()
            .map(|s| JoinSource {
                ty: overlay(&base, &mut std::iter::once(self.atom_layer(&s.atom))),
                ctx: s.context,
                branch_ctx: s.context,
                never_returns: false,
                value: None,
                reason: s.reason.clone(),
            })
            .collect();
        let record = JoinRecord {
            var: TyVar(u32::MAX),
            sources,
            list: false,
            list_node: None,
            candidates: false,
            guide_node: None,
            match_guide: false,
        };
        crate::typeck::refine_ctx::join_type(solver, ctx, &record, solver.join_limit(ctx))
            .and_then(|ty| flatten(&ty).first().cloned().flatten())
    }

    fn evaluate_rule(&self, solver: &Solver, ctx: &Body<'_, '_>, index: usize) -> ITy {
        let Some(rule) = self.rules.get(index) else {
            return ITy::Error;
        };
        match &rule.kind {
            LayerRule::CallSignature {
                source,
                call,
                parameter,
                arity,
                partial,
            } => {
                let ty = self.read_type(source);
                let mut base = &ty;
                while let ITy::Refined(r) = base {
                    base = &r.base;
                }
                let ITy::Fn(function) = base else {
                    return ITy::Error;
                };
                if let Some(partial) = partial {
                    return partial.project(function, *call);
                }
                match parameter {
                    Some(index) => function.params.get(*index).map_or(ITy::Error, |param| {
                        crate::typeck::calls::bind_parameter(*call, *index, param)
                    }),
                    None => crate::typeck::calls::bind_result(*call, *arity, &function.ret),
                }
            }
            LayerRule::Operator(pending) => pending.evaluate(solver, ctx, &rule.target),
            LayerRule::Destination { ty } => self.read_type(ty),
            LayerRule::ReturnErase { source } => erase_return(&self.read_type(source)),
            LayerRule::TryError { source } => {
                let ty = self.read_type(source);
                let mut base = &ty;
                while let ITy::Refined(refined) = base {
                    base = &refined.base;
                }
                match base {
                    ITy::Con(_, args, _) => args.get(1).cloned().unwrap_or(ITy::Error),
                    ITy::Var(_)
                    | ITy::Fn(_)
                    | ITy::Param(_)
                    | ITy::App(..)
                    | ITy::Rigid { .. }
                    | ITy::Error
                    | ITy::Refined(_) => ITy::Error,
                }
            }
            LayerRule::Join { record } => {
                let mut record = record.clone();
                for source in &mut record.sources {
                    source.ty = self.read_type(&source.ty);
                }
                if record.list {
                    crate::typeck::refine_ctx::join_list_type(
                        solver,
                        ctx,
                        &record,
                        solver.join_limit(ctx),
                    )
                } else {
                    crate::typeck::refine_ctx::join_type(
                        solver,
                        ctx,
                        &record,
                        solver.join_limit(ctx),
                    )
                }
                .unwrap_or(ITy::Error)
            }
        }
    }
}
/// 具体化する戻り値と効果で型引数が現れる向きを合成する。未確定の引数の変数を
/// そのまま辿るため、芯へ解いた変数の内側にある既存の篩を選び直さない。
#[inline(never)]
fn non_positive_result_arguments(
    ctx: &Body<'_, '_>,
    rules: &[Rule],
    immediate_pipes: &HashSet<NodeId>,
) -> BTreeSet<u32> {
    let mut variables = BTreeSet::new();
    for (_, (arguments, _)) in ctx.type_args.iter() {
        for argument in arguments {
            if let IArg::Ty(ITy::Var(variable)) = argument {
                variables.insert(variable.0);
            }
        }
    }
    let mut defaults = BTreeSet::new();
    for (node, _) in ctx.type_args.iter() {
        if let Some(ITy::Fn(function)) = ctx.expr_types.get(node) {
            collect_non_positive_arguments(
                &function.ret,
                Polarity::Positive,
                &variables,
                ctx,
                &mut defaults,
            );
            // Fail の型は正規化した等しさで比べるため、関数自身の効果行でも不変である。
            // 選ぶのは型引数の頂上だけで、値の部分型の義務は残す
            // （設計書 02-05「Determining refinement layers」、01-07「Typed failures」）。
            for failure in &function.effect.failures {
                collect_non_positive_arguments(
                    failure,
                    Polarity::Both,
                    &variables,
                    ctx,
                    &mut defaults,
                );
            }
        }
    }
    // 外へ出る穴の関数も生成する型である。その場で適用するパイプの右辺は、
    // 穴の引数に後から別の値を渡せないので、この源では数えない。
    // 元の関数の戻り値の負・不変の位置は上の源で引き続き数える。
    for rule in rules {
        if let LayerRule::CallSignature {
            source: ITy::Fn(function),
            call,
            partial: Some(partial),
            ..
        } = &rule.kind
            && matches!(partial.projection, PartialProjection::Function(_))
            && !immediate_pipes.contains(call)
        {
            let projected = partial.project(function, *call);
            collect_non_positive_arguments(
                &projected,
                Polarity::Positive,
                &variables,
                ctx,
                &mut defaults,
            );
        }
    }
    defaults
}

#[inline(never)]
fn collect_non_positive_arguments(
    ty: &ITy,
    polarity: Polarity,
    variables: &BTreeSet<u32>,
    ctx: &Body<'_, '_>,
    defaults: &mut BTreeSet<u32>,
) {
    let mut work = vec![(ty, polarity)];
    while let Some((ty, polarity)) = work.pop() {
        match ty {
            ITy::Var(variable) => {
                if polarity != Polarity::Positive && variables.contains(&variable.0) {
                    defaults.insert(variable.0);
                }
            }
            ITy::Refined(refined) => work.push((&refined.base, polarity)),
            ITy::Con(con, arguments, _) => {
                let variances = ctx.con_variances(con, arguments.len());
                work.extend(
                    arguments
                        .iter()
                        .zip(variances)
                        .map(|(ty, variance)| (ty, polarity.compose(variance))),
                );
            }
            ITy::App(_, arguments) => {
                work.extend(arguments.iter().map(|ty| (ty, Polarity::Both)));
            }
            ITy::Fn(function) => {
                work.push((&function.ret, polarity));
                work.extend(function.params.iter().map(|ty| (ty, polarity.flip())));
                work.extend(
                    function
                        .effect
                        .failures
                        .iter()
                        .map(|ty| (ty, Polarity::Both)),
                );
            }
            ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => {}
        }
    }
}

/// セルの原子と同じ前順で、変性の表から各位置の極性を求める。
/// 不変の印と行き先の候補が同じ位置・同じ向きを読むために共用する。
fn polarities(ty: &ITy, ctx: &Body<'_, '_>) -> Vec<Polarity> {
    let mut result = Vec::new();
    let mut work = vec![(ty, Polarity::Positive)];
    while let Some((mut ty, polarity)) = work.pop() {
        while let ITy::Refined(refined) = ty {
            ty = &refined.base;
        }
        result.push(polarity);
        match ty {
            ITy::Con(con, args, _) => {
                let variances = ctx.con_variances(con, args.len());
                work.extend(
                    args.iter()
                        .zip(variances)
                        .rev()
                        .map(|(ty, variance)| (ty, polarity.compose(variance))),
                );
            }
            ITy::App(_, args) => work.extend(args.iter().rev().map(|ty| (ty, Polarity::Both))),
            ITy::Fn(f) => {
                work.extend(
                    f.effect
                        .failures
                        .iter()
                        .rev()
                        .map(|ty| (ty, Polarity::Both)),
                );
                work.push((&f.ret, polarity));
                work.extend(f.params.iter().rev().map(|ty| (ty, polarity.flip())));
            }
            ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error | ITy::Refined(_) => {}
        }
    }
    result
}

fn variable_owners(ty: &ITy) -> Vec<Owner> {
    let mut owners = Vec::new();
    let mut work = vec![ty];
    while let Some(ty) = work.pop() {
        match ty {
            ITy::Var(v) => owners.push(Owner::Variable(v.0)),
            ITy::Refined(r) => work.push(&r.base),
            ITy::Con(..)
            | ITy::Fn(_)
            | ITy::Param(_)
            | ITy::App(..)
            | ITy::Rigid { .. }
            | ITy::Error => work.extend(children(ty)),
        }
    }
    owners
}
fn erase_return(ty: &ITy) -> ITy {
    match ty {
        ITy::Refined(r) => erase_return(&r.base),
        ITy::Con(c, args, ix) => ITy::Con(*c, args.iter().map(erase_return).collect(), ix.clone()),
        ITy::App(h, args) => ITy::App(*h, args.iter().map(erase_return).collect()),
        ITy::Fn(_) | ITy::Var(_) | ITy::Param(_) | ITy::Rigid { .. } | ITy::Error => ty.clone(),
    }
}

/// 依存先から決める。二度の DFS はどちらも陽な積み重ねで行う。
fn components(roots: &[usize], edges: &BTreeMap<usize, BTreeSet<usize>>) -> Vec<Vec<usize>> {
    let mut seen = BTreeSet::new();
    let mut order = Vec::new();
    for root in roots {
        let mut stack = vec![(*root, false)];
        while let Some((node, exit)) = stack.pop() {
            if exit {
                order.push(node);
                continue;
            }
            if !seen.insert(node) {
                continue;
            }
            stack.push((node, true));
            if let Some(deps) = edges.get(&node) {
                stack.extend(deps.iter().map(|dep| (*dep, false)));
            }
        }
    }
    let mut reverse = BTreeMap::<usize, Vec<usize>>::new();
    for (node, deps) in edges {
        for dep in deps {
            reverse.entry(*dep).or_default().push(*node);
        }
    }
    seen.clear();
    let mut result = Vec::new();
    for node in order.into_iter().rev() {
        if seen.contains(&node) {
            continue;
        }
        let mut component = Vec::new();
        let mut stack = vec![node];
        while let Some(node) = stack.pop() {
            if !seen.insert(node) {
                continue;
            }
            component.push(node);
            if let Some(deps) = reverse.get(&node) {
                stack.extend(deps);
            }
        }
        result.push(component);
    }
    result.reverse();
    result
}

fn is_use(reason: &Reason) -> bool {
    matches!(
        reason.kind,
        ReasonKind::IfNoElse
            | ReasonKind::ExprStmt
            | ReasonKind::FnBody
            | ReasonKind::LambdaReturn
            | ReasonKind::Logic { .. }
            | ReasonKind::FailureType
    )
}

#[cfg(test)]
pub(in crate::typeck) mod observations {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]
    use super::*;
    use crate::syntax::ast::{FnDecl, Item};
    use crate::typeck::{
        context::lift,
        decls::{Decls, Scope},
        refine_ctx,
        test_support::check_files,
    };
    use crate::types::{TyCon, builtin::BuiltinTypeId as B};
    /// 既存の公開入口で前段と宣言を検査し、同じ表を使って生成・解決の境界を観測する。
    /// 大域の観測先を作らず、本体の状態の寿命をこの呼び出しに閉じる。
    pub(in crate::typeck) fn observe(source: &str, mut inspect: impl FnMut(&str, &Body<'_, '_>)) {
        observe_mut(source, |name, ctx| inspect(name, ctx));
    }

    /// 解決の後の本体を書き換えられる観測。
    pub(in crate::typeck) fn observe_mut(
        source: &str,
        mut inspect: impl FnMut(&str, &mut Body<'_, '_>),
    ) {
        let (load, resolved, out, _) = check_files(&[("layers.bnt", source)], false);
        assert!(load.diagnostics.is_empty(), "{:?}", load.diagnostics);
        assert!(
            resolved.diagnostics.is_empty(),
            "{:?}",
            resolved.diagnostics
        );
        let mut decls = Decls::new(&load.modules, &load.asts, &load.sources, &resolved);
        decls.out = out;
        decls.impl_index = Some(crate::typeck::traits::shared_table(&decls));
        for top in &load.asts[0].decls {
            if let Item::Fn(function) = &top.item {
                observe_function(&mut decls, function, &mut inspect);
            }
        }
    }

    fn observe_function(
        decls: &mut Decls<'_>,
        function: &FnDecl,
        inspect: &mut impl FnMut(&str, &mut Body<'_, '_>),
    ) {
        let Some(block) = &function.body else {
            return;
        };
        let id = decls.binding(function.id).unwrap();
        let scheme = decls.out.decl_types.get(id).unwrap().clone();
        let (scope, _) = decls.parameters(
            &function.type_params,
            Scope::default(),
            scheme.clone(),
            false,
        );
        let mut ctx = Body::for_definition(decls, id, scope, scheme).unwrap();
        ctx.push_value_context(ValueCtxEntry::Fact {
            pred: Pred::True,
            append: true,
        });
        ctx.owner = Some(function.id);
        ctx.return_annotation = Some(function.ret.span());
        ctx.prepare_scope(id);
        let mut locals = Vec::new();
        for (index, (param, ty)) in function
            .params
            .iter()
            .zip(ctx.scheme.params.clone())
            .enumerate()
        {
            let ty = refine_ctx::bind_param_locals(index, &lift(&ty), &locals);
            let binding = ctx.decls.binding(param.id).unwrap();
            ctx.locals.insert(binding, ty.clone());
            ctx.push_value_context(ValueCtxEntry::Binding {
                binding,
                ty: ty.clone(),
            });
            ctx.record_type(param.id, ty);
            locals.push(binding);
        }
        ctx.ret = Some(refine_ctx::bind_result_locals(
            &lift(&ctx.scheme.ret),
            &locals,
        ));
        let result = ctx.block(block);
        crate::typeck::generate::equal(
            &mut ctx,
            ITy::Con(
                TyCon::Builtin(B::UNIT),
                Vec::new(),
                crate::types::builtin::RangeIndex::TOP,
            ),
            result,
            block.span,
            ReasonKind::FnBody,
        );
        let constraints = std::mem::take(&mut ctx.constraints);
        let mut solver = std::mem::take(&mut ctx.solver);
        solver.solve(&mut ctx, constraints);
        ctx.solver = solver;
        inspect(&function.name.text, &mut ctx);
        // 第三相を同じ本体で実行し、層を書いた束縛が変わらないことを確かめる。
        // 第三相で型が変わるのは、新たな診断による Error への回復だけとする。
        let before: Vec<_> = (0..ctx.solver.vars.len())
            .map(|index| {
                ctx.solver
                    .zonk(&ITy::Var(TyVar(u32::try_from(index).unwrap())))
            })
            .collect();
        let diagnostics = ctx.diagnostics.len();
        ctx.finish();
        for (index, ty) in before.iter().enumerate() {
            let after = ctx
                .solver
                .zonk(&ITy::Var(TyVar(u32::try_from(index).unwrap())));
            assert!(
                after == *ty || matches!(after, ITy::Error) && ctx.diagnostics.len() > diagnostics,
                "Third-phase binding changed: {} variable {index}: {ty:?} -> {after:?}",
                function.name.text
            );
        }
    }

    #[test]
    fn candidate_join_type_requires_matching_core() {
        use crate::proof::query::StepLimit;
        use crate::typeck::infer::{IRefinedTy, ITy};
        use crate::typeck::refine_ctx::candidate_join_type;
        use crate::types::builtin::RangeIndex;
        use crate::types::refine::{BinderName, Pred, SharedPred};
        let source = "function f(flag: Boolean) -> Integer\n  return if flag then 1 else 2 end if\nend function\n";
        observe_mut(source, |name, ctx| {
            if name != "f" {
                return;
            }
            let record = ctx
                .joins
                .iter()
                .find(|record| !record.sources.is_empty())
                .cloned()
                .expect("join record");
            let inner = IRefinedTy {
                base: ITy::Con(TyCon::Builtin(B::INTEGER), Vec::new(), RangeIndex::TOP),
                binder: BinderName("v".to_owned()),
                pred: SharedPred::new(Pred::True),
            };
            let Some(guide_node) = record.guide_node else {
                return;
            };
            let flow = {
                let block = ctx
                    .decls
                    .asts
                    .iter()
                    .flat_map(|module| &module.decls)
                    .find_map(|declaration| {
                        let crate::syntax::ast::Item::Fn(function) = &declaration.item else {
                            return None;
                        };
                        (function.name.text == name)
                            .then_some(function.body.as_ref())
                            .flatten()
                    })
                    .expect("function body");
                crate::typeck::candidate_flow::CandidateFlow::build(ctx.decls, block)
            };
            ctx.candidate_flow = Some(Box::new(flow));
            ctx.join_candidates = vec![crate::typeck::candidate_flow::Candidate {
                ty: ITy::Refined(Box::new(IRefinedTy {
                    base: ITy::Refined(Box::new(inner)),
                    binder: BinderName("v".to_owned()),
                    pred: SharedPred::new(Pred::True),
                })),
                origins: vec![crate::typeck::candidate_flow::FlowNode::Expr(guide_node)],
            }];
            let mut recorder = crate::typeck::refine_check::ConditionRecorder::new(false, true);
            assert!(
                candidate_join_type(
                    ctx,
                    &record,
                    StepLimit::default_limit(),
                    &std::collections::HashMap::new(),
                    &mut recorder,
                )
                .is_none()
            );
        });
    }

    #[test]
    fn candidate_join_type_reports_missing_flow_node_internally() {
        use crate::proof::query::StepLimit;
        use crate::typeck::refine_ctx::candidate_join_type;
        let source = "function f(flag: Boolean) -> Integer\n  return if flag then 1 else 2 end if\nend function\n";
        observe_mut(source, |name, ctx| {
            if name != "f" {
                return;
            }
            let record = ctx
                .joins
                .iter()
                .find(|record| record.candidates && !record.sources.is_empty())
                .cloned()
                .expect("join record");
            let before = ctx.diagnostics.len();
            let mut recorder = crate::typeck::refine_check::ConditionRecorder::new(false, true);
            assert!(
                candidate_join_type(
                    ctx,
                    &record,
                    StepLimit::default_limit(),
                    &std::collections::HashMap::new(),
                    &mut recorder,
                )
                .is_none()
            );
            assert!(
                ctx.diagnostics[before..].iter().any(|diagnostic| {
                    diagnostic.kind == crate::diag::ReportKind::Internal
                        && diagnostic
                            .notes
                            .iter()
                            .any(|note| note.contains("candidate join has no flow graph"))
                }),
                "{:#?}",
                ctx.diagnostics
            );
            let mut without_guide = record.clone();
            without_guide.guide_node = None;
            let before = ctx.diagnostics.len();
            assert!(
                candidate_join_type(
                    ctx,
                    &without_guide,
                    StepLimit::default_limit(),
                    &std::collections::HashMap::new(),
                    &mut recorder,
                )
                .is_none()
            );
            assert!(
                ctx.diagnostics[before..].iter().any(|diagnostic| {
                    diagnostic.kind == crate::diag::ReportKind::Internal
                        && diagnostic
                            .notes
                            .iter()
                            .any(|note| note.contains("candidate join has no guide node"))
                }),
                "{:#?}",
                ctx.diagnostics
            );
        });
    }
}

/// 被演算子の芯が解けるまで関係の選択を保留する。大きい材料は規則の箱へ入れ、
/// 式を辿る再帰の枠と Solver の大きさを増やさない（設計書 02-05「Determining refinement layers」）。
#[derive(Clone)]
pub(in crate::typeck) struct PendingOperator {
    pub node: NodeId,
    pub op: OpName,
    pub operands: Vec<ITy>,
    pub candidates: Vec<ValueCandidate>,
}
impl PendingOperator {
    #[inline(never)]
    fn evaluate(&self, solver: &Solver, ctx: &Body<'_, '_>, result: &ITy) -> ITy {
        let base = core(&solver.zonk(result));
        // 決め終えた成分の層が束縛へ戻っていても、第一相で解いた芯だけを使う。
        // 被演算子の層のセルにも、行き先の層にも依存しない（設計書 02-05「Determining refinement layers」）。
        let operands: Vec<_> = self
            .operands
            .iter()
            .map(|ty| core(&solver.zonk(ty)))
            .collect();
        debug_assert!(
            operands.iter().all(|ty| !ty.has_refinement()),
            "L1: 演算子の芯への層の混入"
        );
        if matches!(self.op, OpName::Bin(BinOp::IntDiv | BinOp::Mod)) && !ctx.refined_context {
            return base;
        }
        let pred = match (self.op, operands.as_slice()) {
            (OpName::Bin(op), [left, right]) => {
                let Some(precise) = precise_binary(op, left, right) else {
                    return base;
                };
                let left_slot = Term::Var(TermVar::ArgSlot {
                    call: self.node,
                    index: 0,
                });
                let right_slot = Term::Var(TermVar::ArgSlot {
                    call: self.node,
                    index: 1,
                });
                match precise {
                    PreciseBinary::Compare(sort) => {
                        let Some(relation) = comparison_relation(op, sort, &left_slot, &right_slot)
                        else {
                            return base;
                        };
                        predicate_iff(relation.clone(), relation)
                    }
                    PreciseBinary::Equal(sort) => {
                        let relation = equality_relation(op, sort, left_slot, right_slot);
                        predicate_iff(relation.clone(), relation)
                    }
                    PreciseBinary::Add => Pred::Eq(
                        Term::Var(TermVar::Bound(0)),
                        Term::Add(Box::new(left_slot), Box::new(right_slot)),
                    ),
                    PreciseBinary::Sub => Pred::Eq(
                        Term::Var(TermVar::Bound(0)),
                        Term::Add(
                            Box::new(left_slot),
                            Box::new(Term::Neg(Box::new(right_slot))),
                        ),
                    ),
                    PreciseBinary::IntDiv => Pred::Eq(
                        Term::Var(TermVar::Bound(0)),
                        logic_app(LogicBuiltin::IntDiv, left_slot, right_slot),
                    ),
                    PreciseBinary::IntMod => Pred::Eq(
                        Term::Var(TermVar::Bound(0)),
                        logic_app(LogicBuiltin::IntMod, left_slot, right_slot),
                    ),
                }
            }
            (OpName::Un(UnOp::Neg), [operand])
                if base_builtin(operand).is_some_and(integer_negate) =>
            {
                Pred::Eq(
                    Term::Var(TermVar::Bound(0)),
                    Term::Neg(Box::new(Term::Var(TermVar::ArgSlot {
                        call: self.node,
                        index: 0,
                    }))),
                )
            }
            _ => return base,
        };
        let open = ITy::Refined(Box::new(IRefinedTy {
            base,
            binder: BinderName("value".to_owned()),
            pred: crate::types::refine::SharedPred::new(pred),
        }));
        let mut terms: Vec<_> = operands
            .iter()
            .zip(&self.candidates)
            .map(|(ty, value)| crate::typeck::generate::obligation_value(ty, value.clone()))
            .collect();
        // 二項は両方が値の式として移せるときだけ閉じる（CheckOpenInfer の binary）。
        if terms.iter().any(Option::is_none) {
            terms.fill(None);
        }
        crate::typeck::refine_ctx::close_call_result(
            self.node,
            &open,
            &operands,
            &terms,
            &ctx.decls.out.adts,
        )
    }
}

/// 演算子の結果に付ける精密な関係（設計書 02-05「Determining refinement layers」）。
/// 関係を持たない演算子は `None` とし、結果を基の型のままにする。
#[derive(Clone)]
enum PreciseBinary {
    /// 大小比較。結果は Bool で、自己が真であることと関係の同値。
    Compare(Sort),
    /// スカラーの等号・不等号。結果は Bool で、自己が真であることと関係の同値。
    Equal(Sort),
    /// 整数の加算。結果は同じ整数幅で、`v = lhs + rhs`。
    Add,
    /// 整数の減算。結果は同じ整数幅で、`v = lhs - rhs`。
    Sub,
    /// 整数の商。結果は `v = intDiv(lhs, rhs)`。
    IntDiv,
    /// 整数の余り。結果は `v = intMod(lhs, rhs)`。
    IntMod,
}

/// 演算子の精密な関係を選ぶ。被演算子の型が確定していて、精密な関係を与える
/// sort のときだけ選ぶ（Float・Decimal の算術、乗算・除算・剰余、String の
/// 大小比較、スカラーでない型の eq/ne は対象外。設計書 02-05「Determining refinement layers」）。
fn precise_binary(op: BinOp, left: &ITy, right: &ITy) -> Option<PreciseBinary> {
    let left = base_builtin(left)?;
    let right = base_builtin(right)?;
    match op {
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            let sort = comparison_sort(left)?;
            (sort == comparison_sort(right)?).then_some(PreciseBinary::Compare(sort))
        }
        BinOp::Eq | BinOp::Ne => {
            let sort = equality_sort(left)?;
            (left == right).then_some(PreciseBinary::Equal(sort))
        }
        BinOp::Add if integer_arithmetic(left) && integer_arithmetic(right) => {
            Some(PreciseBinary::Add)
        }
        BinOp::Sub if integer_arithmetic(left) && integer_arithmetic(right) => {
            Some(PreciseBinary::Sub)
        }
        BinOp::IntDiv if integer_arithmetic(left) && integer_arithmetic(right) => {
            Some(PreciseBinary::IntDiv)
        }
        BinOp::Mod if integer_arithmetic(left) && integer_arithmetic(right) => {
            Some(PreciseBinary::IntMod)
        }
        BinOp::Add
        | BinOp::Sub
        | BinOp::Mul
        | BinOp::Div
        | BinOp::IntDiv
        | BinOp::Mod
        | BinOp::And
        | BinOp::Or => None,
    }
}

/// 第一相で解いた型の芯から組み込みの型を読む。層は選択に使わない。
fn base_builtin(ty: &ITy) -> Option<B> {
    let mut core = ty;
    while let ITy::Refined(refined) = core {
        core = &refined.base;
    }
    match core {
        ITy::Con(TyCon::Builtin(builtin), args, _) if args.is_empty() => Some(*builtin),
        ITy::Con(..)
        | ITy::Fn(_)
        | ITy::Param(_)
        | ITy::App(..)
        | ITy::Rigid { .. }
        | ITy::Error
        | ITy::Refined(_)
        | ITy::Var(_) => None,
    }
}

/// 大小比較の結果に付ける sort。対象は次の型に限る（整数八種・Character・Decimal・
/// Float 二幅）だけを返す。String・Boolean・Unit は精密な行を持たない。
fn comparison_sort(builtin: B) -> Option<Sort> {
    match builtin {
        B::INTEGER
        | B::INTEGER8
        | B::INTEGER16
        | B::INTEGER32
        | B::BYTE
        | B::UNSIGNED_INTEGER16
        | B::UNSIGNED_INTEGER32
        | B::UNSIGNED_INTEGER64 => Some(Sort::Integer),
        B::CHARACTER => Some(Sort::Character),
        B::DECIMAL => Some(Sort::Decimal),
        B::FLOAT => Some(Sort::Float64),
        B::FLOAT32 => Some(Sort::Float32),
        _ => None,
    }
}

/// 等号・不等号の結果に付ける sort。大小比較の型に Boolean・String・Unit を加えた十五の
/// スカラーの型に限る。data・list・map・set などの構造の比較には精密な行を置かない。
fn equality_sort(builtin: B) -> Option<Sort> {
    match builtin {
        B::BOOLEAN => Some(Sort::Boolean),
        B::STRING => Some(Sort::String),
        B::UNIT => Some(Sort::Unit),
        other => comparison_sort(other),
    }
}

/// 等号・不等号の関係。整数の各幅と Byte は整数の等号とその否定、ほかの型は `compare`
/// とし、篩の `=`・`<>` の写しと同じ形にする（形式化の `StandardEqualityPrecision.Kind.atom`）。
fn equality_relation(op: BinOp, sort: Sort, left: Term, right: Term) -> Pred {
    let negated = op == BinOp::Ne;
    if sort == Sort::Integer {
        let eq = Pred::Eq(left, right);
        return if negated { Pred::Not(Box::new(eq)) } else { eq };
    }
    Pred::Compare {
        sort,
        op: if negated {
            Comparison::Ne
        } else {
            Comparison::Eq
        },
        left,
        right,
    }
}

/// 加減算の精密な行を持つ整数の幅。Byte の算術は表に無い。
fn integer_arithmetic(builtin: B) -> bool {
    matches!(
        builtin,
        B::INTEGER
            | B::INTEGER8
            | B::INTEGER16
            | B::INTEGER32
            | B::UNSIGNED_INTEGER16
            | B::UNSIGNED_INTEGER32
            | B::UNSIGNED_INTEGER64
    )
}

/// 負号の精密な行を持つ符号付きの整数の幅。
fn integer_negate(builtin: B) -> bool {
    matches!(
        builtin,
        B::INTEGER | B::INTEGER8 | B::INTEGER16 | B::INTEGER32
    )
}

/// 比較の種類を `Pred::Compare` の比較へ移す。`Eq`・`Ne` は大小比較の
/// 腕へ来ない（Lean の `Comparison` と同じ）。
fn comparison_of(op: BinOp) -> Option<Comparison> {
    match op {
        BinOp::Lt => Some(Comparison::Lt),
        BinOp::Le => Some(Comparison::Le),
        BinOp::Gt => Some(Comparison::Gt),
        BinOp::Ge => Some(Comparison::Ge),
        BinOp::Add
        | BinOp::Sub
        | BinOp::Mul
        | BinOp::Div
        | BinOp::IntDiv
        | BinOp::Mod
        | BinOp::Eq
        | BinOp::Ne
        | BinOp::And
        | BinOp::Or => None,
    }
}

/// 大小比較の関係（Lean の `StandardOrderResponse.predicate`）。整数は
/// 大小の原子、それ以外は sort 付きの比較を使う。`greater`・`greaterOrEqual`
/// は引数を入れ替える（設計書 02-05「Determining refinement layers」）。
fn comparison_relation(op: BinOp, sort: Sort, left: &Term, right: &Term) -> Option<Pred> {
    if sort == Sort::Integer {
        return Some(match op {
            BinOp::Lt => Pred::Lt(left.clone(), right.clone()),
            BinOp::Le => Pred::Le(left.clone(), right.clone()),
            BinOp::Gt => Pred::Lt(right.clone(), left.clone()),
            BinOp::Ge => Pred::Le(right.clone(), left.clone()),
            BinOp::Add
            | BinOp::Sub
            | BinOp::Mul
            | BinOp::Div
            | BinOp::IntDiv
            | BinOp::Mod
            | BinOp::Eq
            | BinOp::Ne
            | BinOp::And
            | BinOp::Or => return None,
        });
    }
    Some(Pred::Compare {
        sort,
        op: comparison_of(op)?,
        left: left.clone(),
        right: right.clone(),
    })
}

/// 自己が真であること（Lean の `boolCond (var 0) true`）。
fn bool_self_true() -> Pred {
    Pred::Compare {
        sort: Sort::Boolean,
        op: Comparison::Eq,
        left: Term::Var(TermVar::Bound(0)),
        right: Term::Boolean(true),
    }
}

/// 二つの述語の同値（Lean の `predicateIff`）。
fn predicate_iff(left: Pred, right: Pred) -> Pred {
    let p = bool_self_true();
    Pred::Or(
        Box::new(Pred::And(Box::new(p.clone()), Box::new(left.clone()))),
        Box::new(Pred::And(
            Box::new(Pred::Not(Box::new(p))),
            Box::new(Pred::Not(Box::new(right))),
        )),
    )
}
