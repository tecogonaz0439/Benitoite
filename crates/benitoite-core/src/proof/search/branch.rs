//! 探索の枝の状態（設計書 01-12「Core calculus formalization with refinements」）。
//!
//! 検査器の `CertificateKernel.refute` と同じく、待ち（todo）と事実（facts）の
//! 二つの並びを持ち、枝を進めるときに先頭の節を読んで事実を足す。探索は枝を
//! 遡るので、枝ごとに並びを複製せず、それぞれ一本の配列と取り消しの記録で持つ。
//! 枝に入るときに記録の長さと二つの配列の長さを印として残し、枝を出るときは
//! 記録を新しい順に戻して印の状態へ復帰する。
//!
//! 取り消しの記録の要素は、作るときに `Cleanup::RollbackEntry` で生成と後始末を
//! 予約する。探索の枝は検査器の枝と同じ遷移で進むので、記録する変更も同じ
//! 形（待ちへの追加・待ちからの取り出し・事実への追加）に限る。事実を消す
//! 規則（`discardFact`）は探索のこの段では使わない。
//!
//! 計上が尽きて記録の要素を予約できないときは、その操作を行わずに
//! `ProofStop::StepsExhausted` を返す。枝を出るときの予約の破棄は残りの予算を
//! 要求しない（`StepMeter::destroy`）ので、途中で止まった枝も記録の分だけ戻せる。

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
    /// 線形式の事実の数。算術をやり直すかの判定に使う。
    linear_facts: usize,
}

/// 取り消しの記録の一要素が戻す変更。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Undo {
    /// 待ちへ足した。戻すときは末尾を取り除く。
    TodoPush,
    /// 待ちから取り出した。戻すときは同じ値を末尾へ足す。
    TodoPop(NnfIx),
    /// 事実へ足した。戻すときは末尾を取り除く。線形式なら線形式の事実の数も戻す。
    FactPush { linear: bool },
}

/// 取り消しの記録の一要素。戻す変更と、その要素の後始末の予約を持つ。
struct JournalEntry<'id> {
    /// 戻す変更。
    undo: Undo,
    /// この要素の生成と後始末の予約。
    reservation: Ticket<'id>,
}

/// 探索の枝の状態。待ちと事実の二つの配列と、取り消しの記録を持つ。
#[derive(Default)]
pub(super) struct Branch<'id> {
    /// 待ちの節の並び。末尾が先頭である。
    todo: Vec<NnfIx>,
    /// 事実の節の並び。位置は証明書の事実の番号に対応する。
    facts: Vec<NnfIx>,
    /// 枝を出るときに新しい順に戻す変更。
    journal: Vec<JournalEntry<'id>>,
    /// 事実のうち線形式のものの数。算術のやり直しの判定に使う。
    linear_facts: usize,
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
            linear_facts: self.linear_facts,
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

    /// 事実の並びの長さ。次に足す事実の位置を求めるための O(1) の読み出しなので
    /// 計上しない。
    pub(super) fn fact_len(&self) -> usize {
        self.facts.len()
    }

    /// 線形式の事実の数。算術をやり直すかの判定に使う O(1) の読み出しなので
    /// 計上しない。
    pub(super) fn linear_fact_count(&self) -> usize {
        self.linear_facts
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
        linear: bool,
        meter: &mut StepMeter<'id, S>,
    ) -> Result<(), ProofStop> {
        let linear_facts = if linear {
            self.linear_facts
                .checked_add(1)
                .ok_or(ProofStop::Malformed)?
        } else {
            self.linear_facts
        };
        let reservation = meter.create(Cleanup::RollbackEntry)?;
        self.facts.push(node);
        self.linear_facts = linear_facts;
        self.journal.push(JournalEntry {
            undo: Undo::FactPush { linear },
            reservation,
        });
        Ok(())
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
        if self.todo.len() != mark.todo
            || self.facts.len() != mark.facts
            || self.linear_facts != mark.linear_facts
        {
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
            Undo::FactPush { linear } => {
                let linear_facts = if linear {
                    self.linear_facts
                        .checked_sub(1)
                        .ok_or(ProofStop::Malformed)?
                } else {
                    self.linear_facts
                };
                if self.facts.pop().is_none() {
                    return Err(ProofStop::Malformed);
                }
                self.linear_facts = linear_facts;
                Ok(())
            }
        }
    }
}
