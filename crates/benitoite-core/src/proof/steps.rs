//! `proof-steps-v1` の計上器（設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//!
//! 状態は Lean の `StepAccounting.StepState` と同じく、上限・使用数・未消費の
//! 予約の集合を持つ。一つの基本操作は使用数を 1 増やし、一要素の生成は使用数を
//! 1 増やして後始末の予約を一つ同時に確保する。予約の破棄は使用数を 1 増やし、
//! 予約の集合からその組を一度だけ取り除く。破棄は残りの予算を要求しない。
//!
//! 予約は計上器ごとの不変の寿命の印を持つ。別の計上器の予約を渡す形は
//! コンパイルの誤りになり、予約を別の計上器の集合へ移せない。

use std::marker::PhantomData;

/// 計上の版。Lean の `StepAccounting.version` と同じ字面。
pub const STEPS_VERSION: &str = "proof-steps-v1";

/// 計上の段。Lean の `StepAccounting.Phase` と同じ七つ。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Phase {
    Input,
    Normalize,
    Search,
    Realize,
    WriteCertificate,
    CheckCertificate,
    Cleanup,
}

/// 一つの基本操作の種類。Lean の `StepAccounting.Operation` と同じ十一種。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Operation {
    ReadByte,
    CompareByte,
    Node,
    Edge,
    Element,
    Add,
    Sub,
    Mul,
    Divide,
    Negate,
    CompareWord,
}

/// 後始末の種類。Lean の `StepAccounting.Cleanup` と同じ四つ。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Cleanup {
    Handle,
    Body,
    RollbackEntry,
    StackEntry,
}

/// 計上を止める理由。Lean の `ProofStop` と同じ三つで、互いに区別する。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ProofStop {
    Malformed,
    CoefficientRepresentation,
    StepsExhausted,
}

/// 計上器ごとの印。不変の寿命の引数で、別の計上器の予約を渡す形をコンパイルの
/// 誤りにする（関数の引数と戻り値の位置が同じ寿命なので、`'id` は変わらない）。
type Brand<'id> = PhantomData<fn(&'id ()) -> &'id ()>;

/// 後始末の予約（Lean の `Ticket = Nat × Cleanup`）。複製できず、破棄が消費する。
#[derive(PartialEq, Eq, Debug)]
#[must_use]
pub struct Ticket<'id> {
    id: u64,
    cleanup: Cleanup,
    brand: Brand<'id>,
}

impl<'id> Ticket<'id> {
    /// 予約の番号。同じ計上器の生成の順に増える。
    pub fn id(&self) -> u64 {
        self.id
    }

    /// 予約した後始末の種類。
    pub fn cleanup(&self) -> Cleanup {
        self.cleanup
    }
}

/// 計上した操作の一つ。Lean の `StepAccounting.Action` と同じ三つ。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action {
    Work { phase: Phase, op: Operation },
    Create(Cleanup),
    Destroy { id: u64, cleanup: Cleanup },
}

/// 計上した操作の記録先。交換の書き出しとテストが使う。計上の判定には関わらない。
pub trait ActionSink {
    /// 成功した操作を一つ記録する。
    fn record(&mut self, action: Action);
}

/// 何も記録しない記録先。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct NoRecord;

impl ActionSink for NoRecord {
    fn record(&mut self, _action: Action) {}
}

/// 操作を末尾へ足す記録先。
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ActionLog {
    pub actions: Vec<Action>,
}

impl ActionSink for ActionLog {
    fn record(&mut self, action: Action) {
        self.actions.push(action);
    }
}

/// 計上器の使用数と予約数。Lean の `StepState` の使用数・予約数の読み出しに当たる。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StepUsage {
    pub limit: u64,
    pub used: u64,
    pub reserved: u64,
}

/// 上限・使用数・未消費の予約の集合を持つ計上器。Lean の `StepState` に当たる。
///
/// 予約の番号は集合の添字であり、破棄しても番号を使い回さない。そのため、
/// 予約の重複がなく、全ての番号が生成の回数より小さいという Lean の不変条件を保つ。
pub struct StepMeter<'id, S: ActionSink> {
    limit: u64,
    used: u64,
    reserved: u64,
    pending: Vec<Option<Cleanup>>,
    sink: S,
    brand: Brand<'id>,
}

/// 計上器を作って `f` に渡し、`f` の後に残った予約を Lean の `pending` の順
/// （新しい予約から）に一度ずつ破棄して記録する（Lean の `rollback_all`）。
///
/// 破棄は残りの予算を要求しない。したがって `f` が上限まで使っていても、
/// 残った予約はすべて使用済みへ移る。
pub fn with_meter<S: ActionSink, R>(
    limit: u64,
    sink: S,
    f: impl for<'id> FnOnce(&mut StepMeter<'id, S>) -> R,
) -> (R, StepUsage, S) {
    let mut meter: StepMeter<'_, S> = StepMeter {
        limit,
        used: 0,
        reserved: 0,
        pending: Vec::new(),
        sink,
        brand: PhantomData,
    };
    let result = f(&mut meter);
    meter.rollback_all();
    let usage = meter.usage();
    (result, usage, meter.sink)
}

impl<'id, S: ActionSink> StepMeter<'id, S> {
    /// 一つの基本操作。使用数＋予約数＋1 が上限以下のときだけ数える
    /// （Lean の `stepAction` の `work`）。
    pub fn work(&mut self, phase: Phase, op: Operation) -> Result<(), ProofStop> {
        let required = self
            .used
            .checked_add(self.reserved)
            .and_then(|total| total.checked_add(1))
            .ok_or(ProofStop::StepsExhausted)?;
        if required > self.limit {
            return Err(ProofStop::StepsExhausted);
        }
        self.used = self.used.checked_add(1).ok_or(ProofStop::StepsExhausted)?;
        self.sink.record(Action::Work { phase, op });
        Ok(())
    }

    /// `count` 回の同じ基本操作。足りなければ、収まる分だけ数えてから止める。
    /// これは Lean の `execute` が返す停止した接頭辞と同じ状態である。
    pub fn work_many(&mut self, phase: Phase, op: Operation, count: u64) -> Result<(), ProofStop> {
        let committed = self.used.saturating_add(self.reserved);
        let capacity = self.limit.saturating_sub(committed);
        let counted = count.min(capacity);
        self.used = self
            .used
            .checked_add(counted)
            .ok_or(ProofStop::StepsExhausted)?;
        for _ in 0..counted {
            self.sink.record(Action::Work { phase, op });
        }
        if counted == count {
            Ok(())
        } else {
            Err(ProofStop::StepsExhausted)
        }
    }

    /// 一要素の生成と、その後始末の予約。使用数＋予約数＋2 が上限以下のときだけ
    /// 数える（Lean の `stepAction` の `create`）。
    pub fn create(&mut self, cleanup: Cleanup) -> Result<Ticket<'id>, ProofStop> {
        let required = self
            .used
            .checked_add(self.reserved)
            .and_then(|total| total.checked_add(2))
            .ok_or(ProofStop::StepsExhausted)?;
        if required > self.limit {
            return Err(ProofStop::StepsExhausted);
        }
        // 予約の番号は上限の範囲で作る。生成のたびに使用数と予約数が 1 ずつ増えるので、
        // 番号は上限 u64 に収まり、`usize` から `u64` への変換は失敗しない。
        let index = self.pending.len();
        let Ok(id) = u64::try_from(index) else {
            return Err(ProofStop::StepsExhausted);
        };
        let used = self.used.checked_add(1).ok_or(ProofStop::StepsExhausted)?;
        let reserved = self
            .reserved
            .checked_add(1)
            .ok_or(ProofStop::StepsExhausted)?;
        self.used = used;
        self.reserved = reserved;
        self.pending.push(Some(cleanup));
        self.sink.record(Action::Create(cleanup));
        Ok(Ticket {
            id,
            cleanup,
            brand: PhantomData,
        })
    }

    /// 予約の集合にある同じ組を一度だけ使用済みへ移す。無ければ `Malformed`
    /// （Lean の `stepAction` の `destroy`）。残りの予算を要求しない。
    pub fn destroy(&mut self, ticket: Ticket<'id>) -> Result<(), ProofStop> {
        self.destroy_reserved(ticket.id(), ticket.cleanup())
    }

    /// 番号と後始末の組で予約を破棄する。
    ///
    /// 予約の番号を保管している木が、結果として残らない節の予約を破棄するために
    /// 使う。`Ticket` を保持していない場合でも、番号と組が予約の集合と一致すれば
    /// 同じ遷移になる。
    pub(crate) fn destroy_reserved(&mut self, id: u64, cleanup: Cleanup) -> Result<(), ProofStop> {
        let Ok(index) = usize::try_from(id) else {
            return Err(ProofStop::Malformed);
        };
        let slot = self.pending.get_mut(index).ok_or(ProofStop::Malformed)?;
        if *slot != Some(cleanup) {
            return Err(ProofStop::Malformed);
        }
        // 予約の集合にある組を取り除くので、予約数は 1 以上ある。
        let used = self.used.checked_add(1).ok_or(ProofStop::Malformed)?;
        let reserved = self.reserved.checked_sub(1).ok_or(ProofStop::Malformed)?;
        *slot = None;
        self.used = used;
        self.reserved = reserved;
        self.sink.record(Action::Destroy { id, cleanup });
        Ok(())
    }

    /// 現在の使用数と予約数。
    pub fn usage(&self) -> StepUsage {
        StepUsage {
            limit: self.limit,
            used: self.used,
            reserved: self.reserved,
        }
    }

    /// 上限から使用数と予約数を引いた残り。Lean の `StepState.remaining` に当たる。
    pub fn remaining(&self) -> u64 {
        self.limit
            .saturating_sub(self.used.saturating_add(self.reserved))
    }

    /// 残った予約を Lean の `pending` の順（新しい予約から）に一度ずつ破棄する。
    fn rollback_all(&mut self) {
        for index in (0..self.pending.len()).rev() {
            let cleanup = match self.pending.get(index) {
                Some(Some(cleanup)) => *cleanup,
                _ => continue,
            };
            // 予約の番号は上限の範囲で作るので、この変換は失敗しない。失敗したときに
            // 偽の破棄を記録せずに止めるのは、記録と状態を食い違わせないためである。
            let Ok(id) = u64::try_from(index) else {
                return;
            };
            let ticket = Ticket {
                id,
                cleanup,
                brand: PhantomData,
            };
            if self.destroy(ticket).is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    // 計上器の状態遷移と Lean の `StepAccounting` の対応を確かめる。テストの失敗は
    // panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]
    use super::*;
    use std::marker::PhantomData;

    /// 計上器の観察した状態。`with_meter` の終わりの破棄の前の値である。
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Observed {
        stop: Option<ProofStop>,
        usage: StepUsage,
        pending: Vec<(u64, Cleanup)>,
        remaining: u64,
    }

    /// 計上器の未消費の予約を Lean の `pending` の順（新しい予約から）に並べる。
    fn lean_pending<S: ActionSink>(meter: &StepMeter<'_, S>) -> Vec<(u64, Cleanup)> {
        let mut pending = Vec::new();
        for index in (0..meter.pending.len()).rev() {
            if let Some(Some(cleanup)) = meter.pending.get(index) {
                pending.push((u64::try_from(index).unwrap(), *cleanup));
            }
        }
        pending
    }

    /// Lean の `StepState` の写し。番号は生成の順に増え、予約は新しいものが先頭である。
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct LeanState {
        limit: u64,
        used: u64,
        pending: Vec<(u64, Cleanup)>,
        next: u64,
    }

    impl LeanState {
        fn initial(limit: u64) -> Self {
            Self {
                limit,
                used: 0,
                pending: Vec::new(),
                next: 0,
            }
        }

        fn reserved(&self) -> u64 {
            u64::try_from(self.pending.len()).unwrap()
        }

        fn remaining(&self) -> u64 {
            self.limit - (self.used + self.reserved())
        }

        fn valid(&self) -> bool {
            if self.used + self.reserved() > self.limit {
                return false;
            }
            for (position, (id, _)) in self.pending.iter().enumerate() {
                if *id >= self.next {
                    return false;
                }
                let repeated = self
                    .pending
                    .iter()
                    .skip(position + 1)
                    .any(|(other, _)| other == id);
                if repeated {
                    return false;
                }
            }
            true
        }

        /// Lean の `StepAccounting.stepAction` の写し。
        fn step_action(&self, action: Action) -> Result<Self, ProofStop> {
            match action {
                Action::Work { .. } => {
                    if self.used + self.reserved() < self.limit {
                        let mut next = self.clone();
                        next.used += 1;
                        Ok(next)
                    } else {
                        Err(ProofStop::StepsExhausted)
                    }
                }
                Action::Create(cleanup) => {
                    if self.used + self.reserved() + 2 <= self.limit {
                        let mut next = self.clone();
                        next.used += 1;
                        next.pending.insert(0, (self.next, cleanup));
                        next.next += 1;
                        Ok(next)
                    } else {
                        Err(ProofStop::StepsExhausted)
                    }
                }
                Action::Destroy { id, cleanup } => {
                    let found = self.pending.iter().position(|(ticket_id, ticket_cleanup)| {
                        *ticket_id == id && *ticket_cleanup == cleanup
                    });
                    match found {
                        Some(position) => {
                            let mut next = self.clone();
                            next.pending.remove(position);
                            next.used += 1;
                            Ok(next)
                        }
                        None => Err(ProofStop::Malformed),
                    }
                }
            }
        }

        /// Lean の `runActions` の写し。最後まで成功した状態だけを返す。
        fn run_actions(&self, actions: &[Action]) -> Result<Self, ProofStop> {
            let mut state = self.clone();
            for action in actions {
                state = state.step_action(*action)?;
            }
            Ok(state)
        }

        /// Lean の `execute` の写し。停止した接頭辞の状態も返す。
        fn execute(&self, actions: &[Action]) -> (Self, Option<ProofStop>) {
            let mut state = self.clone();
            for action in actions {
                match state.step_action(*action) {
                    Ok(next) => state = next,
                    Err(reason) => return (state, Some(reason)),
                }
            }
            (state, None)
        }
    }

    #[derive(Clone, Copy, Debug)]
    enum Step {
        Work,
        Create(Cleanup),
        Destroy { id: u64, cleanup: Cleanup },
    }

    struct Row {
        name: &'static str,
        limit: u64,
        steps: &'static [Step],
        stop: Option<ProofStop>,
        used: u64,
        reserved: u64,
        pending: &'static [(u64, Cleanup)],
    }

    /// Lean の `StepAccounting.stepAction` の `work`・`create`・`destroy` と同じ
    /// 状態遷移を、`StepMeter` の入口で上限の境界ごとに比べる。
    #[test]
    fn work_create_destroy_match_lean_step_action() {
        let rows = [
            // Lean: `StepAccounting.stepAction` の `work`。使用数＋予約数＋1 が上限に等しい。
            Row {
                name: "work_at_limit",
                limit: 1,
                steps: &[Step::Work],
                stop: None,
                used: 1,
                reserved: 0,
                pending: &[],
            },
            // Lean: `stepAction` の `work`。上限 0 では一操作も数えない。
            Row {
                name: "work_exhausted",
                limit: 0,
                steps: &[Step::Work],
                stop: Some(ProofStop::StepsExhausted),
                used: 0,
                reserved: 0,
                pending: &[],
            },
            // Lean: `stepAction` の `work`。予約も使用数として上限を占める。
            Row {
                name: "work_blocked_by_reservation",
                limit: 2,
                steps: &[Step::Create(Cleanup::Handle), Step::Work],
                stop: Some(ProofStop::StepsExhausted),
                used: 1,
                reserved: 1,
                pending: &[(0, Cleanup::Handle)],
            },
            // Lean: `stepAction` の `create`。使用数＋予約数＋2 が上限に等しい。
            Row {
                name: "create_at_limit",
                limit: 2,
                steps: &[Step::Create(Cleanup::Handle)],
                stop: None,
                used: 1,
                reserved: 1,
                pending: &[(0, Cleanup::Handle)],
            },
            // Lean: `stepAction` の `create`。上限 1 では生成も予約もしない。
            Row {
                name: "create_exhausted",
                limit: 1,
                steps: &[Step::Create(Cleanup::Handle)],
                stop: Some(ProofStop::StepsExhausted),
                used: 0,
                reserved: 0,
                pending: &[],
            },
            // Lean: `stepAction` の `create`。前の予約が二つ目の生成の余地を減らす。
            Row {
                name: "create_blocked_by_reservation",
                limit: 3,
                steps: &[Step::Create(Cleanup::Handle), Step::Create(Cleanup::Body)],
                stop: Some(ProofStop::StepsExhausted),
                used: 1,
                reserved: 1,
                pending: &[(0, Cleanup::Handle)],
            },
            // Lean: `stepAction` の `destroy`。生成の直後は残り 0 だが破棄は成功する。
            Row {
                name: "destroy_with_zero_remaining",
                limit: 2,
                steps: &[
                    Step::Create(Cleanup::Handle),
                    Step::Destroy {
                        id: 0,
                        cleanup: Cleanup::Handle,
                    },
                ],
                stop: None,
                used: 2,
                reserved: 0,
                pending: &[],
            },
            // Lean: `stepAction` の `destroy`。番号は同じでも種類が違えば予約に無い。
            Row {
                name: "destroy_with_wrong_cleanup",
                limit: 3,
                steps: &[
                    Step::Create(Cleanup::Handle),
                    Step::Destroy {
                        id: 0,
                        cleanup: Cleanup::Body,
                    },
                ],
                stop: Some(ProofStop::Malformed),
                used: 1,
                reserved: 1,
                pending: &[(0, Cleanup::Handle)],
            },
            // Lean: `stepAction` の `destroy`。生成していない番号は予約に無い。
            Row {
                name: "destroy_unknown_id",
                limit: 3,
                steps: &[Step::Destroy {
                    id: 0,
                    cleanup: Cleanup::Handle,
                }],
                stop: Some(ProofStop::Malformed),
                used: 0,
                reserved: 0,
                pending: &[],
            },
        ];

        for row in rows {
            let ((observed, mid_len), final_usage, log) =
                with_meter(row.limit, ActionLog::default(), |meter| {
                    let mut stop = None;
                    for step in row.steps {
                        let result = match *step {
                            Step::Work => meter.work(Phase::Input, Operation::ReadByte),
                            Step::Create(cleanup) => meter.create(cleanup).map(|ticket| {
                                assert_eq!(ticket.cleanup(), cleanup);
                            }),
                            Step::Destroy { id, cleanup } => meter.destroy(Ticket {
                                id,
                                cleanup,
                                brand: PhantomData,
                            }),
                        };
                        if let Err(reason) = result {
                            stop = Some(reason);
                            break;
                        }
                    }
                    let observed = Observed {
                        stop,
                        usage: meter.usage(),
                        pending: lean_pending(meter),
                        remaining: meter.remaining(),
                    };
                    (observed, meter.sink.actions.len())
                });

            assert_eq!(observed.stop, row.stop, "{}: 停止の理由", row.name);
            assert_eq!(observed.usage.limit, row.limit, "{}: 上限", row.name);
            assert_eq!(observed.usage.used, row.used, "{}: 使用数", row.name);
            assert_eq!(
                observed.usage.reserved, row.reserved,
                "{}: 予約数",
                row.name
            );
            assert_eq!(observed.pending, row.pending, "{}: 予約の集合", row.name);
            assert_eq!(
                observed.remaining,
                row.limit - row.used - row.reserved,
                "{}: 残り",
                row.name
            );
            assert!(
                observed.usage.used + observed.usage.reserved <= row.limit,
                "{}: 使用数＋予約数が上限以下",
                row.name
            );

            // 同じ操作列を Lean の `execute` の写しに当てた停止した接頭辞の状態とも一致する。
            let mut actions = Vec::new();
            for step in row.steps {
                match *step {
                    Step::Work => actions.push(Action::Work {
                        phase: Phase::Input,
                        op: Operation::ReadByte,
                    }),
                    Step::Create(cleanup) => actions.push(Action::Create(cleanup)),
                    Step::Destroy { id, cleanup } => actions.push(Action::Destroy { id, cleanup }),
                }
            }
            let (expected, expected_stop) = LeanState::initial(row.limit).execute(&actions);
            assert_eq!(expected_stop, row.stop, "{}: Lean の停止", row.name);
            assert_eq!(expected.used, row.used, "{}: Lean の使用数", row.name);
            assert_eq!(
                expected.reserved(),
                row.reserved,
                "{}: Lean の予約数",
                row.name
            );
            assert_eq!(
                expected.pending.as_slice(),
                row.pending,
                "{}: Lean の集合",
                row.name
            );
            assert!(expected.valid(), "{}: Lean の妥当性", row.name);
            assert_eq!(observed.stop, expected_stop, "{}: 停止の一致", row.name);
            assert_eq!(
                observed.usage.used, expected.used,
                "{}: 使用数の一致",
                row.name
            );
            assert_eq!(
                observed.usage.reserved,
                expected.reserved(),
                "{}: 予約数の一致",
                row.name
            );
            assert_eq!(
                observed.pending, expected.pending,
                "{}: 予約の集合の一致",
                row.name
            );
            assert_eq!(
                observed.remaining,
                expected.remaining(),
                "{}: 残りの一致",
                row.name
            );

            // 終わりの破棄は、残った予約を一つずつ記録し、使用数を予約の数だけ増やす。
            assert_eq!(
                observed.usage.reserved as usize,
                row.pending.len(),
                "{}: 予約数と集合の長さ",
                row.name
            );
            assert_eq!(
                log.actions.len(),
                mid_len + row.pending.len(),
                "{}: 終わりの破棄の記録",
                row.name
            );
            assert_eq!(final_usage.reserved, 0, "{}: 終わりの予約数", row.name);
            assert_eq!(
                final_usage.used,
                row.used + row.reserved,
                "{}: 終わりの使用数",
                row.name
            );
            for &(id, cleanup) in row.pending {
                let count = log
                    .actions
                    .get(mid_len..)
                    .unwrap()
                    .iter()
                    .filter(|action| {
                        matches!(
                            action,
                            Action::Destroy {
                                id: destroyed,
                                cleanup: destroyed_cleanup,
                            } if *destroyed == id && *destroyed_cleanup == cleanup
                        )
                    })
                    .count();
                assert_eq!(
                    count, 1,
                    "{}: 予約 ({}, {:?}) の破棄",
                    row.name, id, cleanup
                );
            }
        }
    }

    #[derive(Clone, Copy, Debug)]
    enum Setup {
        None,
        Create(Cleanup),
    }

    struct ManyRow {
        name: &'static str,
        limit: u64,
        setup: Setup,
        count: u64,
        stop: Option<ProofStop>,
        used: u64,
        reserved: u64,
    }

    /// `work_many` は収まる分だけ数えて止まり、記録も成功した接頭辞だけになる。
    /// 状態は Lean の `execute` を同じ操作列に当てた結果と一致する。
    #[test]
    fn work_many_keeps_the_stopped_prefix() {
        let rows = [
            ManyRow {
                name: "counts_the_prefix_at_the_limit",
                limit: 3,
                setup: Setup::None,
                count: 5,
                stop: Some(ProofStop::StepsExhausted),
                used: 3,
                reserved: 0,
            },
            ManyRow {
                name: "counts_exactly_to_the_limit",
                limit: 2,
                setup: Setup::None,
                count: 2,
                stop: None,
                used: 2,
                reserved: 0,
            },
            ManyRow {
                name: "zero_count_changes_nothing",
                limit: 0,
                setup: Setup::None,
                count: 0,
                stop: None,
                used: 0,
                reserved: 0,
            },
            ManyRow {
                name: "reservation_reduces_the_capacity",
                limit: 4,
                setup: Setup::Create(Cleanup::Handle),
                count: 3,
                stop: Some(ProofStop::StepsExhausted),
                used: 3,
                reserved: 1,
            },
            ManyRow {
                name: "reservation_permits_the_rest",
                limit: 5,
                setup: Setup::Create(Cleanup::Handle),
                count: 3,
                stop: None,
                used: 4,
                reserved: 1,
            },
        ];

        for row in rows {
            let ((observed, mid_len), final_usage, log) =
                with_meter(row.limit, ActionLog::default(), |meter| {
                    if let Setup::Create(cleanup) = row.setup {
                        let ticket = meter.create(cleanup).unwrap();
                        assert_eq!(ticket.id(), 0);
                    }
                    let stop = meter
                        .work_many(Phase::Search, Operation::Node, row.count)
                        .err();
                    let observed = Observed {
                        stop,
                        usage: meter.usage(),
                        pending: lean_pending(meter),
                        remaining: meter.remaining(),
                    };
                    (observed, meter.sink.actions.len())
                });

            let mut actions = Vec::new();
            if let Setup::Create(cleanup) = row.setup {
                actions.push(Action::Create(cleanup));
            }
            for _ in 0..row.count {
                actions.push(Action::Work {
                    phase: Phase::Search,
                    op: Operation::Node,
                });
            }
            let model = LeanState::initial(row.limit);
            let (expected, expected_stop) = model.execute(&actions);

            assert_eq!(expected_stop, row.stop, "{}: 停止の理由", row.name);
            assert_eq!(expected.used, row.used, "{}: Lean の使用数", row.name);
            assert_eq!(
                expected.reserved(),
                row.reserved,
                "{}: Lean の予約数",
                row.name
            );
            assert!(expected.valid(), "{}: Lean の妥当性", row.name);

            // 計上器の停止した接頭辞の状態は、Lean の `execute` の状態と一致する。
            assert_eq!(observed.stop, expected_stop, "{}: 停止", row.name);
            assert_eq!(observed.usage.used, expected.used, "{}: 使用数", row.name);
            assert_eq!(
                observed.usage.reserved,
                expected.reserved(),
                "{}: 予約数",
                row.name
            );
            assert_eq!(
                observed.pending, expected.pending,
                "{}: 予約の集合",
                row.name
            );
            assert_eq!(
                observed.remaining,
                expected.remaining(),
                "{}: 残り",
                row.name
            );

            // 記録は成功した接頭辞だけで、そこから再生した状態も同じになる。
            let replayed = model
                .run_actions(log.actions.get(..mid_len).unwrap())
                .unwrap();
            assert_eq!(replayed, expected, "{}: 記録の再生", row.name);
            assert_eq!(
                log.actions.len(),
                mid_len + expected.pending.len(),
                "{}: 終わりの破棄の記録",
                row.name
            );
            assert_eq!(final_usage.reserved, 0, "{}: 終わりの予約数", row.name);
            assert_eq!(
                final_usage.used,
                expected.used + expected.reserved(),
                "{}: 終わりの使用数",
                row.name
            );
        }
    }

    /// 終わりの破棄は、残った予約を新しいものから順に一度ずつ記録する。
    #[test]
    fn finish_destroys_pending_in_lean_order() {
        let limit = 6;
        let ((observed, mid_len), final_usage, log) =
            with_meter(limit, ActionLog::default(), |meter| {
                let first = meter.create(Cleanup::Handle).unwrap();
                let second = meter.create(Cleanup::Body).unwrap();
                let third = meter.create(Cleanup::StackEntry).unwrap();
                assert_eq!((first.id(), second.id(), third.id()), (0, 1, 2));
                meter.destroy(second).unwrap();

                let observed = Observed {
                    stop: None,
                    usage: meter.usage(),
                    pending: lean_pending(meter),
                    remaining: meter.remaining(),
                };
                (observed, meter.sink.actions.len())
            });

        assert_eq!(
            observed,
            Observed {
                stop: None,
                usage: StepUsage {
                    limit,
                    used: 4,
                    reserved: 2,
                },
                pending: vec![(2, Cleanup::StackEntry), (0, Cleanup::Handle)],
                remaining: 0,
            }
        );
        assert_eq!(mid_len, 4);
        assert_eq!(
            final_usage,
            StepUsage {
                limit,
                used: 6,
                reserved: 0,
            }
        );

        let expected = vec![
            Action::Create(Cleanup::Handle),
            Action::Create(Cleanup::Body),
            Action::Create(Cleanup::StackEntry),
            Action::Destroy {
                id: 1,
                cleanup: Cleanup::Body,
            },
            Action::Destroy {
                id: 2,
                cleanup: Cleanup::StackEntry,
            },
            Action::Destroy {
                id: 0,
                cleanup: Cleanup::Handle,
            },
        ];
        assert_eq!(log.actions, expected);

        // 明示に破棄した予約は終わりの破棄に現れず、残った予約はちょうど一度だけ現れる。
        let rollback = log.actions.get(mid_len..).unwrap();
        assert_eq!(rollback.len(), 2);
        for &(id, cleanup) in &observed.pending {
            let count = rollback
                .iter()
                .filter(|action| {
                    matches!(
                        action,
                        Action::Destroy {
                            id: destroyed,
                            cleanup: destroyed_cleanup,
                        } if *destroyed == id && *destroyed_cleanup == cleanup
                    )
                })
                .count();
            assert_eq!(count, 1, "予約 ({}, {:?}) の破棄", id, cleanup);
        }

        let model = LeanState::initial(limit);
        let replayed = model.run_actions(&log.actions).unwrap();
        assert!(replayed.valid());
        assert!(replayed.pending.is_empty());
        assert_eq!(replayed.used, 6);
        assert_eq!(replayed.reserved(), 0);
    }

    /// 記録した操作列を Lean の `runActions` の写しで初期状態から再生すると、
    /// 使用数・予約の集合・妥当性が計上器の状態と一致する。
    #[test]
    fn recorded_actions_replay_to_the_same_state() {
        let limit = 16;
        let ((observed, mid_len), final_usage, log) =
            with_meter(limit, ActionLog::default(), |meter| {
                let handle = meter.create(Cleanup::Handle).unwrap();
                meter.work(Phase::Input, Operation::ReadByte).unwrap();
                let body = meter.create(Cleanup::Body).unwrap();
                meter.work_many(Phase::Search, Operation::Node, 2).unwrap();
                meter.destroy(body).unwrap();
                let stack = meter.create(Cleanup::StackEntry).unwrap();
                meter.destroy(handle).unwrap();
                assert_eq!(stack.id(), 2);

                let observed = Observed {
                    stop: None,
                    usage: meter.usage(),
                    pending: lean_pending(meter),
                    remaining: meter.remaining(),
                };
                (observed, meter.sink.actions.len())
            });

        let model = LeanState::initial(limit);
        let mid_actions = log.actions.get(..mid_len).unwrap();
        let replayed_mid = model.run_actions(mid_actions).unwrap();
        assert!(replayed_mid.valid());
        assert_eq!(replayed_mid.used, observed.usage.used);
        assert_eq!(replayed_mid.reserved(), observed.usage.reserved);
        assert_eq!(replayed_mid.pending, observed.pending);
        assert_eq!(replayed_mid.remaining(), observed.remaining);

        let replayed_final = model.run_actions(&log.actions).unwrap();
        assert!(replayed_final.valid());
        assert!(replayed_final.pending.is_empty());
        assert_eq!(replayed_final.used, final_usage.used);
        assert_eq!(replayed_final.reserved(), final_usage.reserved);
        assert_eq!(final_usage.reserved, 0);
        // 終わりの破棄は残った予約を一度ずつ使用済みへ移すので、使用数はその分だけ増える。
        assert_eq!(
            final_usage.used,
            observed.usage.used + observed.usage.reserved
        );
    }
}
