//! 実行しない検査の入口を複数のスレッドで準備し、結果を入口の順に渡す
//! （設計書 06-04「Non-executing test inspection」）。
//!
//! 主のスレッドだけが、中断の印を読み（各入口を始める前に一度）、報告を書く。作業用のスレッドは
//! 入口の準備だけを行い、結果を主のスレッドへ送る。主のスレッドは、まだ報告していない入口を
//! `WINDOW_PER_WORKER` × スレッドの数より多く始めさせないので、持つ結果の数に上限がある。
//! 検査の最大のメモリは同時に検査する入口の数に比例して増えるので、スレッドの数を `MAX_WORKERS` までとする。

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::ops::ControlFlow;
use std::panic::AssertUnwindSafe;
use std::sync::mpsc;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

/// 作業用のスレッドの数の上限。
const MAX_WORKERS: usize = 8;

/// 作業用のスレッド一つあたり、報告を待つ入口をいくつまで先に始めさせるか。
const WINDOW_PER_WORKER: usize = 2;

/// 作業用のスレッドの名前。
const WORKER_NAME: &str = "benitoite-test-check";

/// `in_order` の終わり方。
pub(super) enum Ending<B> {
    /// すべての入口を渡し終えた。
    Completed,
    /// `may_start` が偽を返した。値は始めなかった最初の入口の番号。
    Declined(usize),
    /// `consume` が止めた。
    Stopped(B),
    /// 作業用のスレッドが `work` の panic で結果を送らずに終わった（処理系の不具合）。
    /// 値は報告していない最初の入口の番号。
    Lost(usize),
}

/// 使う作業用のスレッドの数。入口の数、使える並列の度合い、`MAX_WORKERS` のうち最も小さいもの。
pub(super) fn worker_count(entries: usize) -> usize {
    std::thread::available_parallelism()
        .map_or(1, NonZeroUsize::get)
        .min(MAX_WORKERS)
        .min(entries)
}

/// `count` 個の入口を、`workers` 個の作業用のスレッドで `work` に渡し、結果を番号の順に `consume` へ渡す。
///
/// 主のスレッドは、入口を作業用のスレッドへ渡す前に `may_start` を一度だけ呼ぶ。偽なら、その入口から
/// 先を始めず、始めた入口の結果を順に渡し終えてから `Ending::Declined` を返す。`consume` が止めたら、
/// 始めていた入口の結果は捨てる。`workers` が 1 以下なら、作業用のスレッドを作らず、
/// 「始める前の確かめ・準備・報告」を入口ごとに順に行う。
pub(super) fn in_order<S, T: Send, B>(
    count: usize,
    workers: usize,
    state: &mut S,
    mut may_start: impl FnMut(&mut S) -> bool,
    work: impl Fn(usize) -> T + Sync,
    mut consume: impl FnMut(&mut S, usize, T) -> ControlFlow<B>,
) -> Ending<B> {
    if workers <= 1 {
        return serial(count, state, may_start, work, consume);
    }
    let shared = Shared {
        grants: Mutex::new(Grants::default()),
        ready: Condvar::new(),
    };
    std::thread::scope(|scope| {
        // 主のスレッドが範囲の中で panic しても、待っている作業用のスレッドを起こして終わらせる。
        // そうしないと、範囲の終わりで作業用のスレッドの合流を待ち続ける。
        let _close = CloseOnDrop(&shared);
        let (sender, receiver) = mpsc::channel();
        let mut spawned = 0usize;
        for _ in 0..workers {
            let sender = sender.clone();
            let shared = &shared;
            let work = &work;
            let started = std::thread::Builder::new()
                .name(WORKER_NAME.into())
                .spawn_scoped(scope, move || worker(shared, work, &sender));
            if started.is_ok() {
                spawned = spawned.saturating_add(1);
            }
        }
        // 送り口を作業用のスレッドだけが持つようにし、全員が終わったら受け取りが失敗するようにする。
        drop(sender);
        if spawned == 0 {
            return serial(count, state, &mut may_start, &work, &mut consume);
        }
        let window = spawned.saturating_mul(WINDOW_PER_WORKER);
        let mut granted = 0usize;
        let mut reported = 0usize;
        let mut declined = None;
        let mut pending = BTreeMap::new();
        loop {
            while declined.is_none() && granted < count && granted < reported.saturating_add(window)
            {
                if !may_start(state) {
                    declined = Some(granted);
                    break;
                }
                granted = granted.saturating_add(1);
                shared.lock().allowed = granted;
                shared.ready.notify_one();
            }
            if reported == granted {
                break declined.map_or(Ending::Completed, Ending::Declined);
            }
            let value = loop {
                if let Some(value) = pending.remove(&reported) {
                    break Some(value);
                }
                match receiver.recv() {
                    Ok((index, value)) => {
                        pending.insert(index, value);
                    }
                    Err(_) => break None,
                }
            };
            let Some(value) = value else {
                break Ending::Lost(reported);
            };
            if let ControlFlow::Break(stop) = consume(state, reported, value) {
                break Ending::Stopped(stop);
            }
            reported = reported.saturating_add(1);
        }
    })
}

fn serial<S, T, B>(
    count: usize,
    state: &mut S,
    mut may_start: impl FnMut(&mut S) -> bool,
    work: impl Fn(usize) -> T,
    mut consume: impl FnMut(&mut S, usize, T) -> ControlFlow<B>,
) -> Ending<B> {
    for index in 0..count {
        if !may_start(state) {
            return Ending::Declined(index);
        }
        if let ControlFlow::Break(stop) = consume(state, index, work(index)) {
            return Ending::Stopped(stop);
        }
    }
    Ending::Completed
}

#[derive(Default)]
struct Grants {
    /// 始めてよい入口の数。主のスレッドだけが増やす。
    allowed: usize,
    /// 作業用のスレッドが取った入口の数。
    taken: usize,
    /// 真なら、作業用のスレッドは新しい入口を取らずに終わる。
    closed: bool,
}

struct Shared {
    grants: Mutex<Grants>,
    ready: Condvar,
}

impl Shared {
    // 錠を持つ間に panic する処理はないが、壊れた印が付いても値は一貫しているので、そのまま使う。
    fn lock(&self) -> MutexGuard<'_, Grants> {
        self.grants.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn close(&self) {
        self.lock().closed = true;
        self.ready.notify_all();
    }

    /// 次に始める入口の番号。閉じたら `None`。
    fn take(&self) -> Option<usize> {
        let mut grants = self.lock();
        loop {
            if grants.closed {
                return None;
            }
            if grants.taken < grants.allowed {
                let index = grants.taken;
                grants.taken = index.saturating_add(1);
                return Some(index);
            }
            grants = self
                .ready
                .wait(grants)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// 範囲を出るときに、正常の終わりでも巻き戻しでも、作業用のスレッドを終わらせる。
struct CloseOnDrop<'a>(&'a Shared);

impl Drop for CloseOnDrop<'_> {
    fn drop(&mut self) {
        self.0.close();
    }
}

fn worker<T>(shared: &Shared, work: &impl Fn(usize) -> T, sender: &mpsc::Sender<(usize, T)>) {
    while let Some(index) = shared.take() {
        // `work` の panic は捕らえ、ほかの作業用のスレッドも終わらせる。全員が終わると送り口がなくなり、
        // 主のスレッドの受け取りが失敗して `Ending::Lost` になる。内容は panic hook が記録する。
        let Ok(value) = std::panic::catch_unwind(AssertUnwindSafe(|| work(index))) else {
            shared.close();
            return;
        };
        if sender.send((index, value)).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn collect(count: usize, workers: usize, start_limit: usize) -> (Vec<usize>, usize, String) {
        let mut seen = Vec::new();
        let mut starts = 0usize;
        let ending = in_order(
            count,
            workers,
            &mut seen,
            |_| {
                starts = starts.saturating_add(1);
                starts <= start_limit
            },
            |index| index.saturating_mul(10),
            |seen, index, value| {
                seen.push(value);
                if index == 7 {
                    ControlFlow::Break(index)
                } else {
                    ControlFlow::Continue(())
                }
            },
        );
        let ending = match ending {
            Ending::Completed => "completed".to_owned(),
            Ending::Declined(index) => format!("declined {index}"),
            Ending::Stopped(index) => format!("stopped {index}"),
            Ending::Lost(index) => format!("lost {index}"),
        };
        (seen, starts, ending)
    }

    #[test]
    fn results_arrive_in_entry_order() {
        for workers in [1, 2, 4, 9] {
            let (seen, starts, ending) = collect(6, workers, usize::MAX);
            assert_eq!(seen, vec![0, 10, 20, 30, 40, 50]);
            assert_eq!(starts, 6);
            assert_eq!(ending, "completed");
        }
    }

    #[test]
    fn a_declined_start_reports_the_earlier_entries_and_starts_nothing_later() {
        for workers in [1, 3] {
            let (seen, starts, ending) = collect(6, workers, 2);
            assert_eq!(seen, vec![0, 10]);
            // 断った読み出しも数える。断った後は読まない。
            assert_eq!(starts, 3);
            assert_eq!(ending, "declined 2");
        }
    }

    #[test]
    fn a_stop_discards_the_later_results() {
        for workers in [1, 4] {
            let (seen, _starts, ending) = collect(20, workers, usize::MAX);
            assert_eq!(
                seen,
                (0..8usize)
                    .map(|index| index.saturating_mul(10))
                    .collect::<Vec<_>>()
            );
            assert_eq!(ending, "stopped 7");
        }
    }

    #[test]
    fn entries_ahead_of_the_report_are_bounded_by_the_window() {
        let started = AtomicUsize::new(0);
        let mut most_ahead = 0usize;
        let ending = in_order(
            50,
            3,
            &mut most_ahead,
            |_| true,
            |index| {
                started.fetch_add(1, Ordering::SeqCst);
                index
            },
            |most_ahead, index, _| {
                let ahead = started
                    .load(Ordering::SeqCst)
                    .saturating_sub(index.saturating_add(1));
                *most_ahead = (*most_ahead).max(ahead);
                ControlFlow::<()>::Continue(())
            },
        );
        assert!(matches!(ending, Ending::Completed));
        assert!(
            most_ahead < 3usize.saturating_mul(WINDOW_PER_WORKER),
            "{most_ahead}"
        );
    }

    #[test]
    fn a_panicking_worker_ends_as_lost_after_the_earlier_results() {
        let mut seen = Vec::new();
        let ending = in_order(
            8,
            2,
            &mut seen,
            |_| true,
            |index| {
                if index == 3 {
                    std::panic::resume_unwind(Box::new("worker failure"));
                }
                index
            },
            |seen, _, value| {
                seen.push(value);
                ControlFlow::<()>::Continue(())
            },
        );
        assert!(matches!(ending, Ending::Lost(3)));
        assert_eq!(seen, vec![0, 1, 2]);
    }

    #[test]
    fn a_panicking_consumer_is_propagated_instead_of_waiting() {
        for count in [2, 30] {
            let outcome = std::panic::catch_unwind(|| {
                let mut unit = ();
                in_order(
                    count,
                    3,
                    &mut unit,
                    |_| true,
                    |index| index,
                    |_, index, _| {
                        if index == 1 {
                            std::panic::resume_unwind(Box::new("consumer failure"));
                        }
                        ControlFlow::<()>::Continue(())
                    },
                );
            });
            // 待っている作業用のスレッドを起こしてから、主のスレッドの panic が伝わる。
            assert!(outcome.is_err());
        }
    }
}
