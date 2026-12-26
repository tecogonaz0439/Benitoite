//! 検査のプロファイラ（設計書 02-05「Check profiling」、06-01「Check profile」）。時計の口、段と本体ごとの時間の
//! 記録、本体ごとの採った葉と問い合わせの歩数の集計を置く。
//!
//! `benitoite-core` は自分で時計を読まない。呼出し側が時計の口を検査の入口に渡したときだけ、段と本体の境で時計を
//! 読む。渡さなければ、段と本体の境は分岐を一つ通るだけで、時計を読まない。歩数は会計（`TypeckOutput` の葉と
//! 問い合わせの記録）から数え、会計を変えない。

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::base::{BindingId, Span};
use crate::modules::{ModuleKind, ModuleTable};
use crate::resolve::{BindingKind, ResolveOutput};
use crate::typeck::TypeckOutput;
use crate::typeck::refine_check::LeafClass;

/// 検査の時計の口。単調な時計の、任意の起点からのナノ秒を返す。段のスレッドから読むので `Sync` にする。
pub trait CheckClock: Sync {
    /// 今の時刻（ナノ秒）。前に返した値より小さくならない
    fn now_nanos(&self) -> u64;
}

/// 検査とコンパイルの段（設計書 06-01「Run profile」の段の名前）。並びは段の順である。`execute` は実行の側が
/// 測るので、ここには置かない。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum CheckStage {
    /// 読み込み（字句解析と構文解析を含む）
    Load,
    /// 名前解決（位置の式の前もっての展開と、値でない引数を文の位置へ出す段を含む）
    Resolve,
    /// 型検査の手順 1〜4
    TypecheckDeclarations,
    /// 型検査の手順 5
    TypecheckBodies,
    /// 型検査の手順 6
    ScopeAcceptance,
    /// 型検査の手順 7
    IntervalAnalysis,
    /// 外部の関数の宣言の照合
    ExternalVerification,
    /// 脱糖
    Desugar,
    /// 判定の木への変換とコード生成
    Codegen,
}

impl CheckStage {
    /// プロファイルに書く段の名前
    pub fn name(self) -> &'static str {
        match self {
            CheckStage::Load => "load",
            CheckStage::Resolve => "resolve",
            CheckStage::TypecheckDeclarations => "typecheckDeclarations",
            CheckStage::TypecheckBodies => "typecheckBodies",
            CheckStage::ScopeAcceptance => "scopeAcceptance",
            CheckStage::IntervalAnalysis => "intervalAnalysis",
            CheckStage::ExternalVerification => "externalVerification",
            CheckStage::Desugar => "desugar",
            CheckStage::Codegen => "codegen",
        }
    }
}

/// 本体の種類（06-01「Check profile」の `bodies.kind`）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BodyKind {
    Function,
    Method,
    Constant,
}

impl BodyKind {
    /// プロファイルに書く名前
    pub fn as_str(self) -> &'static str {
        match self {
            BodyKind::Function => "function",
            BodyKind::Method => "method",
            BodyKind::Constant => "constant",
        }
    }
}

/// 一つの本体の時間と歩数（06-01「Check profile」の `bodies` の一行）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BodyProfile {
    /// 定義の束縛
    pub binding: BindingId,
    /// 束縛の名前（検査の報告の `functions[].symbol` と同じ）
    pub symbol: String,
    pub kind: BodyKind,
    /// 束縛の名前の位置
    pub location: Option<Span>,
    /// 標準ライブラリの本体か
    pub library: bool,
    /// 検査の時間（定数は初期化式の検査と評価）。同じ本体を検査し直した回の和
    pub nanos: u64,
    /// 本体の義務の採った葉の歩数の和
    pub adopted: u64,
    /// 採った葉の歩数の最大（葉が無ければ 0）
    pub max_per_leaf: u64,
    /// 本体が行い会計に数えた全ての問い合わせの歩数の和
    pub work: u64,
    /// 採った葉の数
    pub leaves: u64,
}

/// 歩数の多い採った葉（06-01「Check profile」の `topLeaves` の一行）。
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LeafProfile {
    /// 葉の義務を持つ本体の束縛の名前
    pub symbol: String,
    /// 義務の位置
    pub location: Span,
    pub steps: u64,
    pub class: LeafClass,
    /// 判定に選んだ上限
    pub limit: u64,
}

/// 一回の検査で測った時間と歩数。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct CheckProfile {
    /// 走った段と時間（ナノ秒）。段の順に並べ、同じ段の時間は足し合わせる
    pub stages: Vec<(CheckStage, u64)>,
    /// 読み込みの始めから最後の段の終わりまで（ナノ秒）
    pub wall_nanos: u64,
    /// 検査した本体の行。並びは本体の束縛の順で、書き出す側が 06-01 の順に並べ直す
    pub bodies: Vec<BodyProfile>,
    /// 歩数の多い順の採った葉（同じ歩数は義務の順）。最大 20 行
    pub top_leaves: Vec<LeafProfile>,
}

/// `topLeaves` の行の上限
pub const TOP_LEAVES: usize = 20;

/// 段と本体の時間を記録する。検査は段のスレッドの中で一つずつ進むので、内側の可変性で記録する。
pub(crate) struct CheckTimer<'c> {
    clock: &'c dyn CheckClock,
    start: u64,
    last: std::cell::Cell<u64>,
    stages: RefCell<BTreeMap<CheckStage, u64>>,
    bodies: RefCell<BTreeMap<BindingId, u64>>,
}

impl<'c> CheckTimer<'c> {
    pub(crate) fn new(clock: &'c dyn CheckClock) -> Self {
        let start = clock.now_nanos();
        Self {
            clock,
            start,
            last: std::cell::Cell::new(start),
            stages: RefCell::default(),
            bodies: RefCell::default(),
        }
    }

    /// 今の時刻を読む。
    pub(crate) fn now(&self) -> u64 {
        self.clock.now_nanos()
    }

    /// `since` から今までを段 `stage` の時間に足す。
    pub(crate) fn stage(&self, stage: CheckStage, since: u64) {
        let now = self.now();
        self.last.set(now);
        let mut stages = self.stages.borrow_mut();
        let entry = stages.entry(stage).or_insert(0);
        *entry = entry.saturating_add(now.saturating_sub(since));
    }

    /// `since` から今までを本体 `binding` の時間に足す。
    pub(crate) fn body(&self, binding: BindingId, since: u64) {
        let now = self.now();
        let mut bodies = self.bodies.borrow_mut();
        let entry = bodies.entry(binding).or_insert(0);
        *entry = entry.saturating_add(now.saturating_sub(since));
    }

    /// ここまでに測った本体の時間。
    pub(crate) fn body_times(&self) -> BTreeMap<BindingId, u64> {
        self.bodies.borrow().clone()
    }

    /// 測った段と本体の時間を取り出す。`wall_nanos` は始めから最後の段の終わりまでである。
    pub(crate) fn finish(self) -> (Vec<(CheckStage, u64)>, u64, BTreeMap<BindingId, u64>) {
        let wall = self.last.get().saturating_sub(self.start);
        (
            self.stages.into_inner().into_iter().collect(),
            wall,
            self.bodies.into_inner(),
        )
    }
}

// 本体の種類。実装の中の関数は `method`、定数は `constant`、ほかは `function`。
fn body_kind(kind: &BindingKind) -> BodyKind {
    match kind {
        BindingKind::ImplFn { .. } => BodyKind::Method,
        BindingKind::Const => BodyKind::Constant,
        BindingKind::Fn
        | BindingKind::BuiltinFn(_)
        | BindingKind::Data
        | BindingKind::BuiltinType(_)
        | BindingKind::Alias
        | BindingKind::ExternalType
        | BindingKind::Record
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
        | BindingKind::TypeParam { .. }
        | BindingKind::EffectVar { .. }
        | BindingKind::RangeParam { .. }
        | BindingKind::Local(_)
        | BindingKind::RefinementBinder => BodyKind::Function,
    }
}

fn is_library(modules: &ModuleTable, resolved: &ResolveOutput, binding: BindingId) -> bool {
    resolved
        .bindings
        .get(binding)
        .and_then(|info| modules.get(info.module))
        .is_some_and(|module| matches!(module.kind, ModuleKind::Prelude | ModuleKind::Stdlib))
}

/// 本体ごとの時間に、会計の歩数を添えて行を作る（設計書 02-05「Check profiling」）。採った葉の歩数は義務の定義の
/// 束縛（`RefineOutcome::def`）ごとに、問い合わせの歩数は会計が記録した本体の束縛（候補の照会はその本体、ほかは
/// 義務の定義の束縛）ごとに足す。時間を測らなかった本体でも、歩数があれば時間 0 の行にする（和を保つため）。
pub(crate) fn body_rows(
    modules: &ModuleTable,
    resolved: &ResolveOutput,
    types: &TypeckOutput,
    times: &BTreeMap<BindingId, u64>,
) -> (Vec<BodyProfile>, Vec<LeafProfile>) {
    #[derive(Default)]
    struct Steps {
        adopted: u64,
        max: u64,
        work: u64,
        leaves: u64,
    }
    let mut steps: BTreeMap<BindingId, Steps> = BTreeMap::new();
    let mut leaves: Vec<(usize, LeafProfile)> = Vec::new();
    for (order, record) in types.refine_leaves.iter().enumerate() {
        let Some(outcome) = usize::try_from(record.obligation)
            .ok()
            .and_then(|index| types.refine_obligations.get(index))
        else {
            continue;
        };
        let row = steps.entry(outcome.def).or_default();
        row.adopted = row.adopted.saturating_add(record.usage.used);
        row.max = row.max.max(record.usage.used);
        row.leaves = row.leaves.saturating_add(1);
        // 上位の葉の列は、利用者が手数を減らす所を探すためのものなので、標準の本体の葉を
        // 入れない。標準の本体の行には葉と手数を数える（設計書 02-05「Check profiling」）。
        if is_library(modules, resolved, outcome.def) {
            continue;
        }
        let symbol = resolved
            .bindings
            .get(outcome.def)
            .map(|info| info.name.clone())
            .unwrap_or_default();
        leaves.push((
            order,
            LeafProfile {
                symbol,
                location: outcome.reason.span,
                steps: record.usage.used,
                class: record.class,
                limit: record.limit.value,
            },
        ));
    }
    for work in &types.condition_work {
        let binding = match work.candidate_binding {
            Some(binding) => Some(binding),
            None => usize::try_from(work.obligation)
                .ok()
                .and_then(|index| types.refine_obligations.get(index))
                .map(|outcome| outcome.def),
        };
        if let Some(binding) = binding {
            let row = steps.entry(binding).or_default();
            row.work = row.work.saturating_add(work.total_used);
        }
    }
    let mut bindings: Vec<BindingId> = times.keys().copied().collect();
    bindings.extend(steps.keys().copied().filter(|b| !times.contains_key(b)));
    bindings.sort_unstable();
    let rows = bindings
        .into_iter()
        .map(|binding| {
            let info = resolved.bindings.get(binding);
            let counted = steps.get(&binding);
            BodyProfile {
                binding,
                symbol: info.map(|info| info.name.clone()).unwrap_or_default(),
                kind: info.map_or(BodyKind::Function, |info| body_kind(&info.kind)),
                location: info.and_then(|info| info.span),
                library: is_library(modules, resolved, binding),
                nanos: times.get(&binding).copied().unwrap_or(0),
                adopted: counted.map_or(0, |s| s.adopted),
                max_per_leaf: counted.map_or(0, |s| s.max),
                work: counted.map_or(0, |s| s.work),
                leaves: counted.map_or(0, |s| s.leaves),
            }
        })
        .collect();
    // 歩数の降順、同じ歩数は義務の順（記録の順）。
    leaves.sort_by(|(a_order, a), (b_order, b)| {
        b.steps
            .cmp(&a.steps)
            .then_with(|| {
                let obligation = |order: usize| {
                    types
                        .refine_leaves
                        .get(order)
                        .map_or(u32::MAX, |record| record.obligation)
                };
                obligation(*a_order).cmp(&obligation(*b_order))
            })
            .then(a_order.cmp(b_order))
    });
    leaves.truncate(TOP_LEAVES);
    (rows, leaves.into_iter().map(|(_, leaf)| leaf).collect())
}
