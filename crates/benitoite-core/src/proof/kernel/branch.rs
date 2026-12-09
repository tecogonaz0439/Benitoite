//! 反証の枝の状態（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! Lean の `CertificateKernel.refute` は、待ち（todo）と事実（facts）の二つの
//! 並びを引数に持ち、規則ごとに先頭の節を読み、事実を足し、子の枝へ同じ並びを
//! 渡す。このモジュールはその二つの並びを、枝ごとに複製せず、それぞれ一本の
//! 配列と取り消しの記録で持つ。枝に入るときに記録の長さと二つの配列の長さを
//! 印として残し、枝を出るときは記録を新しい順に戻して印の状態へ復帰する。
//!
//! 取り消しの記録の要素は、作るときに `Cleanup::RollbackEntry` で生成と後始末を
//! 予約する。事実の並びから一つの事実を消すときは、消す事実を隣との交換で末尾へ
//! 移してから取り出す。交換の一つ一つを記録の要素にするので、復帰の仕事は
//! 記録の要素の数に比例し、一つの記録に配列の長さに比例する仕事を隠さない
//! （設計書 01-12「Refinement coefficients and primitive-operation accounting」）。
//!
//! 計上が尽きて記録の要素を予約できないときは、その操作を行わずに
//! `ProofStop::StepsExhausted` を返す。途中まで進んだ交換は記録に残るので、
//! 呼び出し側が枝を出るときに同じ記録で戻せる。

use super::super::nnf::NnfIx;
use super::super::steps::{ActionSink, Cleanup, ProofStop, StepMeter, Ticket};

/// 枝に入るときの印。取り消しの記録と二つの配列の、その時点の長さを持つ。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Mark {
    /// 取り消しの記録の長さ。
    journal: usize,
    /// 待ちの配列の長さ。
    todo: usize,
    /// 事実の配列の長さ。
    facts: usize,
}

/// 取り消しの記録の一要素が戻す変更。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Undo {
    /// 待ちへ足した。戻すときは末尾を取り除く。
    TodoPush,
    /// 待ちから取り出した。戻すときは同じ値を末尾へ足す。
    TodoPop(NnfIx),
    /// 事実へ足した。戻すときは末尾を取り除く。
    FactPush,
    /// 事実から取り出した。戻すときは同じ値を末尾へ足す。
    FactPop(NnfIx),
    /// 事実の隣り合う二つを交換した。戻すときは同じ位置を交換する。
    FactSwap {
        /// 交換した左の位置。
        left: usize,
    },
}

/// 取り消しの記録の一要素。戻す変更と、その要素の後始末の予約を持つ。
struct JournalEntry<'id> {
    /// 戻す変更。
    undo: Undo,
    /// この要素の生成と後始末の予約。
    reservation: Ticket<'id>,
}

/// 反証の枝の状態。待ちと事実の二つの配列と、取り消しの記録を持つ。
#[derive(Default)]
pub(super) struct Branch<'id> {
    /// 待ちの節の並び。末尾が先頭である。
    todo: Vec<NnfIx>,
    /// 事実の節の並び。位置は証明書の事実の番号に対応する。
    facts: Vec<NnfIx>,
    /// 枝を出るときに新しい順に戻す変更。
    journal: Vec<JournalEntry<'id>>,
}

impl<'id> Branch<'id> {
    /// 空の枝の状態を作る。
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// 枝に入るときの印を作る。O(1) の読み出しなので計上しない。
    pub(super) fn enter(&self) -> Mark {
        Mark {
            journal: self.journal.len(),
            todo: self.todo.len(),
            facts: self.facts.len(),
        }
    }

    /// 待ちの先頭の節。空なら `None`。O(1) の読み出しなので計上しない。
    pub(super) fn todo_head(&self) -> Option<NnfIx> {
        self.todo.last().copied()
    }

    /// 事実の `index` 番目の節。範囲外なら `None`。O(1) の読み出しなので計上しない。
    pub(super) fn fact(&self, index: u32) -> Option<NnfIx> {
        let index = usize::try_from(index).ok()?;
        self.facts.get(index).copied()
    }

    /// 事実の並び。線形の導出の検査が位置で参照する。O(1) の読み出しなので計上しない。
    pub(super) fn facts(&self) -> &[NnfIx] {
        &self.facts
    }

    /// 待ちの先頭へ一つの節を足す。
    ///
    /// 記録の要素を `Cleanup::RollbackEntry` で予約してから足す。予約できないときは
    /// 足さずに止まる。
    pub(super) fn push_todo<S: ActionSink>(
        &mut self,
        node: NnfIx,
        meter: &mut StepMeter<'id, S>,
    ) -> Result<(), ProofStop> {
        let reservation = meter.create(Cleanup::RollbackEntry)?;
        self.todo.push(node);
        self.journal.push(JournalEntry {
            undo: Undo::TodoPush,
            reservation,
        });
        Ok(())
    }

    /// 待ちの先頭から一つの節を取り出す。空なら `None` を返し、何も計上しない。
    ///
    /// 取り出した節を戻せるように、記録の要素を予約してから取り出す。
    pub(super) fn pop_todo<S: ActionSink>(
        &mut self,
        meter: &mut StepMeter<'id, S>,
    ) -> Result<Option<NnfIx>, ProofStop> {
        if self.todo.is_empty() {
            return Ok(None);
        }
        let reservation = meter.create(Cleanup::RollbackEntry)?;
        let node = self.todo.pop().ok_or(ProofStop::Malformed)?;
        self.journal.push(JournalEntry {
            undo: Undo::TodoPop(node),
            reservation,
        });
        Ok(Some(node))
    }

    /// 事実の末尾へ一つの節を足す。
    ///
    /// 記録の要素を予約してから足す。予約できないときは足さずに止まる。
    pub(super) fn push_fact<S: ActionSink>(
        &mut self,
        node: NnfIx,
        meter: &mut StepMeter<'id, S>,
    ) -> Result<(), ProofStop> {
        let reservation = meter.create(Cleanup::RollbackEntry)?;
        self.facts.push(node);
        self.journal.push(JournalEntry {
            undo: Undo::FactPush,
            reservation,
        });
        Ok(())
    }

    /// 事実の `index` 番目を取り出す。範囲外なら `None` を返し、何も計上しない。
    ///
    /// 取り出した事実を戻せるように、隣り合う交換を一つずつ記録の要素にする。
    /// 交換のそれぞれを予約してから行うので、予約できないときはそこで止まり、
    /// それまでの交換は記録に残る。範囲外の番号を丸めずに `None` とする
    /// （Lean の `eraseIdx` の範囲の確かめと同じである）。
    pub(super) fn remove_fact<S: ActionSink>(
        &mut self,
        index: u32,
        meter: &mut StepMeter<'id, S>,
    ) -> Result<Option<NnfIx>, ProofStop> {
        let Ok(mut position) = usize::try_from(index) else {
            return Ok(None);
        };
        if position >= self.facts.len() {
            return Ok(None);
        }
        while position.saturating_add(1) < self.facts.len() {
            let right = position.saturating_add(1);
            let reservation = meter.create(Cleanup::RollbackEntry)?;
            self.facts.swap(position, right);
            self.journal.push(JournalEntry {
                undo: Undo::FactSwap { left: position },
                reservation,
            });
            position = right;
        }
        let reservation = meter.create(Cleanup::RollbackEntry)?;
        let node = self.facts.pop().ok_or(ProofStop::Malformed)?;
        self.journal.push(JournalEntry {
            undo: Undo::FactPop(node),
            reservation,
        });
        Ok(Some(node))
    }

    /// 枝を出て、印の状態へ戻す。
    ///
    /// 記録を新しい順に戻し、要素ごとの予約を破棄する。破棄は残りの予算を
    /// 要求しない（`StepMeter::destroy`）。記録の要素を戻した後の二つの配列の
    /// 長さが印と違えば、状態が壊れているので `ProofStop::Malformed` で止まる。
    pub(super) fn leave<S: ActionSink>(
        &mut self,
        mark: Mark,
        meter: &mut StepMeter<'id, S>,
    ) -> Result<(), ProofStop> {
        if mark.journal > self.journal.len() {
            return Err(ProofStop::Malformed);
        }
        while self.journal.len() > mark.journal {
            let entry = self.journal.pop().ok_or(ProofStop::Malformed)?;
            self.undo(entry.undo)?;
            meter.destroy(entry.reservation)?;
        }
        if self.todo.len() != mark.todo || self.facts.len() != mark.facts {
            return Err(ProofStop::Malformed);
        }
        Ok(())
    }

    /// 取り消しの記録の一要素を戻す。
    fn undo(&mut self, undo: Undo) -> Result<(), ProofStop> {
        match undo {
            Undo::TodoPush => {
                if self.todo.pop().is_none() {
                    return Err(ProofStop::Malformed);
                }
                Ok(())
            }
            Undo::TodoPop(node) => {
                self.todo.push(node);
                Ok(())
            }
            Undo::FactPush => {
                if self.facts.pop().is_none() {
                    return Err(ProofStop::Malformed);
                }
                Ok(())
            }
            Undo::FactPop(node) => {
                self.facts.push(node);
                Ok(())
            }
            Undo::FactSwap { left } => {
                let right = left.saturating_add(1);
                if right >= self.facts.len() {
                    return Err(ProofStop::Malformed);
                }
                self.facts.swap(left, right);
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」）。
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects
    )]

    use super::*;
    use crate::proof::steps::{Action, ActionLog, NoRecord, with_meter};

    /// 枝の状態を作り、印を取って変更し、枝を出ると元へ戻ることを確かめる。
    #[test]
    fn enter_and_leave_restore_state() {
        with_meter(u64::MAX, NoRecord, |meter| {
            let mut branch = Branch::new();
            for node in [NnfIx(1), NnfIx(2), NnfIx(3)] {
                branch.push_todo(node, meter).unwrap();
            }
            for node in [NnfIx(10), NnfIx(11), NnfIx(12)] {
                branch.push_fact(node, meter).unwrap();
            }

            assert_eq!(branch.todo_head(), Some(NnfIx(3)));
            assert_eq!(branch.fact(1), Some(NnfIx(11)));
            assert_eq!(branch.fact(3), None);

            let outer = branch.enter();
            let empty = branch.enter();
            branch.leave(empty, meter).unwrap();
            assert_eq!(branch.todo, vec![NnfIx(1), NnfIx(2), NnfIx(3)]);
            assert_eq!(branch.facts, vec![NnfIx(10), NnfIx(11), NnfIx(12)]);

            assert_eq!(branch.pop_todo(meter).unwrap(), Some(NnfIx(3)));
            branch.push_todo(NnfIx(4), meter).unwrap();
            branch.push_fact(NnfIx(13), meter).unwrap();
            assert_eq!(branch.remove_fact(1, meter).unwrap(), Some(NnfIx(11)));
            assert_eq!(branch.todo, vec![NnfIx(1), NnfIx(2), NnfIx(4)]);
            assert_eq!(branch.facts, vec![NnfIx(10), NnfIx(12), NnfIx(13)]);

            let inner = branch.enter();
            assert_eq!(branch.pop_todo(meter).unwrap(), Some(NnfIx(4)));
            branch.push_fact(NnfIx(14), meter).unwrap();
            branch.leave(inner, meter).unwrap();
            assert_eq!(branch.todo, vec![NnfIx(1), NnfIx(2), NnfIx(4)]);
            assert_eq!(branch.facts, vec![NnfIx(10), NnfIx(12), NnfIx(13)]);

            branch.leave(outer, meter).unwrap();
            assert_eq!(branch.todo, vec![NnfIx(1), NnfIx(2), NnfIx(3)]);
            assert_eq!(branch.facts, vec![NnfIx(10), NnfIx(11), NnfIx(12)]);

            let middle = branch.enter();
            assert_eq!(branch.remove_fact(1, meter).unwrap(), Some(NnfIx(11)));
            branch.leave(middle, meter).unwrap();
            assert_eq!(branch.facts, vec![NnfIx(10), NnfIx(11), NnfIx(12)]);

            // 内側の印を残したまま外側の枝を出た後、内側の印へ戻ることはできない。
            let outer_again = branch.enter();
            branch.push_todo(NnfIx(5), meter).unwrap();
            let inner_again = branch.enter();
            branch.push_fact(NnfIx(15), meter).unwrap();
            branch.leave(outer_again, meter).unwrap();
            assert_eq!(branch.leave(inner_again, meter), Err(ProofStop::Malformed));
            assert_eq!(branch.todo, vec![NnfIx(1), NnfIx(2), NnfIx(3)]);
            assert_eq!(branch.facts, vec![NnfIx(10), NnfIx(11), NnfIx(12)]);
        });
    }

    /// 記録の要素が `Cleanup::RollbackEntry` で予約され、枝を出るときに
    /// 新しい順に一度ずつ破棄されることを確かめる。
    #[test]
    fn journal_entries_are_reserved_and_released() {
        let ((after_push, after_remove, after_leave), usage, log) =
            with_meter(u64::MAX, ActionLog::default(), |meter| {
                let mut branch = Branch::new();
                let outer = branch.enter();
                branch.push_todo(NnfIx(0), meter).unwrap();
                branch.push_fact(NnfIx(1), meter).unwrap();
                branch.push_fact(NnfIx(2), meter).unwrap();
                let after_push = meter.usage().reserved;
                assert_eq!(after_push, 3);

                let inner = branch.enter();
                assert_eq!(branch.remove_fact(0, meter).unwrap(), Some(NnfIx(1)));
                let after_remove = meter.usage().reserved;
                // 二つの事実の先頭を消すので、交換一つと取り出し一つを記録する。
                assert_eq!(after_remove, 5);
                branch.leave(inner, meter).unwrap();
                assert_eq!(branch.facts, vec![NnfIx(1), NnfIx(2)]);

                branch.leave(outer, meter).unwrap();
                let after_leave = meter.usage().reserved;
                assert_eq!(after_leave, 0);
                assert!(branch.todo.is_empty());
                assert!(branch.facts.is_empty());
                (after_push, after_remove, after_leave)
            });

        assert_eq!(after_push, 3);
        assert_eq!(after_remove, 5);
        assert_eq!(after_leave, 0);
        assert_eq!(usage.reserved, 0);

        let mut created = 0;
        let mut destroyed = Vec::new();
        for action in &log.actions {
            if let Action::Create(Cleanup::RollbackEntry) = action {
                created += 1;
            }
            if let Action::Destroy {
                id,
                cleanup: Cleanup::RollbackEntry,
            } = action
            {
                destroyed.push(*id);
            }
        }
        assert_eq!(created, 5);
        assert_eq!(destroyed, vec![4, 3, 2, 1, 0]);

        // 残りの予算が 0 でも、予約済みの記録は破棄できる。
        let ((released, tight), _, _) = with_meter(2, NoRecord, |meter| {
            let mut branch = Branch::new();
            let mark = branch.enter();
            branch.push_todo(NnfIx(0), meter).unwrap();
            assert_eq!(meter.remaining(), 0);
            branch.leave(mark, meter).unwrap();
            (meter.usage(), meter.remaining())
        });
        assert_eq!(released.reserved, 0);
        assert_eq!(released.used, 2);
        assert_eq!(tight, 0);

        // 予約できないときは、配列を変えずに止まる。
        let ((result, unchanged), _, _) = with_meter(1, NoRecord, |meter| {
            let mut branch = Branch::new();
            let mark = branch.enter();
            let result = branch.push_todo(NnfIx(0), meter);
            assert!(branch.todo.is_empty());
            branch.leave(mark, meter).unwrap();
            (result, meter.usage())
        });
        assert!(matches!(result, Err(ProofStop::StepsExhausted)));
        assert_eq!(unchanged.reserved, 0);
        assert_eq!(unchanged.used, 0);

        // 交換の途中で予約が尽きても、枝を出るときに元の並びへ戻る。
        let ((stopped, after_remove_leave, final_usage), _, _) =
            with_meter(10, NoRecord, |meter| {
                let mut branch = Branch::new();
                let outer = branch.enter();
                for node in [NnfIx(10), NnfIx(11), NnfIx(12)] {
                    branch.push_fact(node, meter).unwrap();
                }
                let mark = branch.enter();
                let stopped = branch.remove_fact(0, meter);
                branch.leave(mark, meter).unwrap();
                assert_eq!(branch.facts, vec![NnfIx(10), NnfIx(11), NnfIx(12)]);
                let after_remove_leave = meter.usage().reserved;
                branch.leave(outer, meter).unwrap();
                (stopped, after_remove_leave, meter.usage())
            });
        assert!(matches!(stopped, Err(ProofStop::StepsExhausted)));
        assert_eq!(after_remove_leave, 3);
        assert_eq!(final_usage.reserved, 0);
        assert_eq!(final_usage.used, 10);
    }
}
