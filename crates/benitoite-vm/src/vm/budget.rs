//! 呼び出しの回数の予算（設計書 02-08「Task switching」）と、
//! 呼び出しの入れ子の上限の計数（02-08「Call nesting limit」）。

use super::{FRAME_COST, REG_COST};

/// 遅い経路の終わりに、タスクを切り替えるか。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlowPathEnd {
    /// 要求を処理しただけなので、同じタスクを続ける
    Continue,
    /// 予算を使い切ったので、実行中のタスクを待ち行列の末尾に移して切り替える
    Switch,
}

/// タスクごとの呼び出しの回数の予算。取り消しと回収の要求を知らせる手段も兼ねる。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Budget {
    remaining: u32,
    /// 要求で 0 にする前の残り（1 以上のときだけ持つ）
    saved: Option<u32>,
}

impl Budget {
    pub const fn new(initial: u32) -> Budget {
        Budget {
            remaining: initial,
            saved: None,
        }
    }

    /// 切り替えの位置の手順 2。予算が 0 でなければ一つ減らして `true`（速い経路）を返す。
    /// 0 なら減らさずに `false`（遅い経路に入る）を返す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn tick(&mut self) -> bool {
        match self.remaining.checked_sub(1) {
            Some(rest) => {
                self.remaining = rest;
                true
            }
            None => false,
        }
    }

    /// 取り消しか回収の要求を知らせる。残りが 1 以上なら退避に足してから 0 にする。予算と退避の和
    /// （割り当て）は変わらない。測らないときは、残りが 1 以上の間は退避が空なので、置き換えと同じである
    /// （設計書 02-08「Profiler sampling」の呼出しの回数の標本の手順 1）。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn interrupt(&mut self) {
        if self.remaining > 0 {
            self.saved = Some(
                self.saved
                    .map_or(self.remaining, |saved| saved.saturating_add(self.remaining)),
            );
            self.remaining = 0;
        }
    }

    /// 割り当て（予算と退避の和。設計書 02-08「Profiler sampling」の呼出しの回数の標本の手順 1）。
    pub fn allowance(&self) -> u64 {
        u64::from(self.remaining).saturating_add(u64::from(self.saved.unwrap_or(0)))
    }

    /// 呼出しの回数の標本の区切り（同節の手順 2）。数え下げ `countdown` が予算 `r` 以下なら、予算を
    /// `countdown − 1` にし、`r − (countdown − 1)` を退避に足す。速い経路は `countdown − 1` 回を数え、
    /// `countdown` 回目の呼出しは退避を持って遅い経路に入る。`countdown` が予算より大きい（または 0）なら変えない。
    /// 退避を予算へ戻すことはしない。
    pub fn carve(&mut self, countdown: u64) {
        let Some(keep) = countdown.checked_sub(1) else {
            return;
        };
        let Ok(keep) = u32::try_from(keep) else {
            return;
        };
        let Some(moved) = self.remaining.checked_sub(keep).filter(|&moved| moved > 0) else {
            return;
        };
        self.remaining = keep;
        self.saved = Some(
            self.saved
                .map_or(moved, |saved| saved.saturating_add(moved)),
        );
    }

    /// 遅い経路の手順 3.2（設計書 02-08「Task switching」）。退避した残りがあれば、そこから 1 を引いた値を予算に戻して `Continue`、
    /// なければ予算を `initial` に戻して `Switch` を返す。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn finish_slow(&mut self, initial: u32) -> SlowPathEnd {
        match self.saved.take() {
            Some(rest) => {
                self.remaining = rest.saturating_sub(1);
                SlowPathEnd::Continue
            }
            None => {
                self.remaining = initial;
                SlowPathEnd::Switch
            }
        }
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn remaining(&self) -> u32 {
        self.remaining
    }
}

/// 呼び出しの入れ子の大きさの計数（実行全体で一つ）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StackMeter {
    frames: u64,
    regs: u64,
    limit_bytes: u64,
}

impl StackMeter {
    pub fn new(limit_bytes: u64) -> StackMeter {
        StackMeter {
            frames: 0,
            regs: 0,
            limit_bytes,
        }
    }

    /// 枠を `frames` 個、レジスタを `regs` 個増やしても上限を超えないか。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn fits(&self, frames: u64, regs: u64) -> bool {
        let f = self.frames.checked_add(frames);
        let r = self.regs.checked_add(regs);
        match (f, r) {
            (Some(f), Some(r)) => Self::bytes_of(f, r).is_some_and(|b| b <= self.limit_bytes),
            _ => false,
        }
    }

    /// 増やす。`fits` で確かめてから呼ぶ。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn grow(&mut self, frames: u64, regs: u64) {
        self.frames = self.frames.saturating_add(frames);
        self.regs = self.regs.saturating_add(regs);
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn shrink(&mut self, frames: u64, regs: u64) {
        self.frames = self.frames.saturating_sub(frames);
        self.regs = self.regs.saturating_sub(regs);
    }

    /// 資源の不足の報告に使う枠の数。
    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    pub fn frames(&self) -> u64 {
        self.frames
    }

    pub fn bytes(&self) -> u64 {
        Self::bytes_of(self.frames, self.regs).unwrap_or(u64::MAX)
    }

    #[cfg_attr(debug_assertions, inline)]
    #[cfg_attr(not(debug_assertions), inline(always))]
    fn bytes_of(frames: u64, regs: u64) -> Option<u64> {
        frames
            .checked_mul(FRAME_COST)?
            .checked_add(regs.checked_mul(REG_COST)?)
    }
}

#[cfg(test)]
mod tests {
    // テストの失敗は panic で表す（AGENTS.md「実装の規約」の「`#[allow]` を書いてよい箇所」）。
    #![allow(clippy::unwrap_used, clippy::arithmetic_side_effects)]

    use super::{Budget, SlowPathEnd};

    // 速い経路で呼出しを `n` 回数え、数えられた回数を返す。
    fn ticks(budget: &mut Budget, n: u32) -> u32 {
        (0..n).filter(|_| budget.tick()).count() as u32
    }

    // 関門: 切り分けは割り当てを変えず、速い経路が `c − 1` 回を数え、`c` 回目は退避を持って遅い経路に入る。
    // 区切りの後の回収の要求は残りを退避に足し、割り当てを変えない。退避から戻した後も、切替えまでの呼出しの数は
    // 切り分けない予算と同じである（設計書 02-08「Profiler sampling」の呼出しの回数の標本の手順 1・2）。
    #[test]
    fn carving_and_requests_keep_the_number_of_calls_before_the_switch() {
        for countdown in [1, 2, 7, 10] {
            for request_after in [None, Some(0), Some(3)] {
                let mut budget = Budget::new(10);
                budget.carve(countdown);
                assert_eq!(budget.allowance(), 10, "{countdown}");
                assert_eq!(budget.remaining(), countdown as u32 - 1);
                let mut calls = 0;
                if let Some(after) = request_after {
                    calls += ticks(&mut budget, after.min(countdown as u32 - 1));
                    budget.interrupt();
                    assert_eq!(budget.allowance(), 10 - u64::from(calls));
                }
                // 切替えまで数える。遅い経路の一回ごとに退避から一つ使う。
                loop {
                    if budget.tick() {
                        calls += 1;
                        continue;
                    }
                    match budget.finish_slow(10) {
                        SlowPathEnd::Continue => calls += 1,
                        SlowPathEnd::Switch => break,
                    }
                }
                assert_eq!(calls, 10, "{countdown} {request_after:?}");
                assert_eq!(budget.remaining(), 10);
            }
        }
    }

    // 関門: 数え下げが予算より大きい（または 0）なら切り分けない。切り分けは退避を予算へ戻さないので、要求が
    // 残した 0 の予算は次の呼出しを遅い経路に送る。
    #[test]
    fn carving_never_moves_the_stash_into_the_budget() {
        let mut budget = Budget::new(5);
        budget.carve(6);
        assert_eq!((budget.remaining(), budget.allowance()), (5, 5));
        budget.carve(0);
        assert_eq!((budget.remaining(), budget.allowance()), (5, 5));
        budget.carve(5);
        assert_eq!((budget.remaining(), budget.allowance()), (4, 5));
        budget.interrupt();
        assert_eq!((budget.remaining(), budget.allowance()), (0, 5));
        budget.carve(1);
        assert_eq!((budget.remaining(), budget.allowance()), (0, 5));
        assert!(!budget.tick());
        assert_eq!(budget.finish_slow(5), SlowPathEnd::Continue);
        assert_eq!((budget.remaining(), budget.allowance()), (4, 4));
    }

    // 関門: 測らないとき（退避が空の間）は、要求が残りを退避に足すのと置き換えるのは同じである。
    #[test]
    fn a_request_without_a_stash_stashes_the_remaining_budget() {
        let mut budget = Budget::new(5);
        assert!(budget.tick());
        budget.interrupt();
        budget.interrupt();
        assert_eq!((budget.remaining(), budget.allowance()), (0, 4));
        assert_eq!(budget.finish_slow(5), SlowPathEnd::Continue);
        assert_eq!(budget.remaining(), 3);
        let mut empty = Budget::new(5);
        assert_eq!(ticks(&mut empty, 5), 5);
        empty.interrupt();
        assert_eq!(empty.finish_slow(5), SlowPathEnd::Switch);
        assert_eq!(empty.remaining(), 5);
    }
}
